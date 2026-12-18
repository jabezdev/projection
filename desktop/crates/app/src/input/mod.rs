mod hid;
mod hidapi;
pub mod midi;
pub mod streamdeck;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use protocol::{Action, InputBindings, InputTrigger, Origin};
use tauri::{Emitter, Manager};

use crate::actions::Dispatcher;
use crate::settings::{load_or_set_aside, write_atomic};

pub const FILENAME: &str = "input-bindings.json";
const LEARN_TIMEOUT: Duration = Duration::from_secs(30);
const DEBOUNCE: Duration = Duration::from_millis(80);

pub struct InputState {
    bindings: RwLock<InputBindings>,
    path: PathBuf,
    learning: Mutex<Option<Instant>>,
    devices: Mutex<InputDevices>,
    pressed: Mutex<HashMap<InputTrigger, Instant>>,
}

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct InputDevices {
    pub midi: Vec<String>,
    pub stream_decks: Vec<String>,
    pub hid: usize,
}

impl InputState {
    pub fn load(dir: &std::path::Path, now_ms: i64) -> (Self, Option<PathBuf>) {
        let path = dir.join(FILENAME);
        let mut loaded = load_or_set_aside::<InputBindings>(&path, now_ms);
        if loaded.value.upgrade() && path.exists() {
            if let Err(e) = write_atomic(&path, &loaded.value) {
                log::warn!("Saving upgraded input bindings: {e}");
            }
        }
        let state = Self { bindings: RwLock::new(loaded.value), path, learning: Mutex::default(), devices: Mutex::default(), pressed: Mutex::default() };
        (state, loaded.set_aside)
    }

    pub fn devices(&self) -> InputDevices {
        self.devices.lock().map(|d| d.clone()).unwrap_or_default()
    }

    pub fn set_devices(&self, update: impl FnOnce(&mut InputDevices)) {
        if let Ok(mut devices) = self.devices.lock() {
            update(&mut devices);
        }
    }

    fn repeated(&self, trigger: &InputTrigger, now: Instant) -> bool {
        let Ok(mut pressed) = self.pressed.lock() else { return false };
        if pressed.len() > 256 {
            pressed.retain(|_, at| now.duration_since(*at) < DEBOUNCE);
        }
        pressed.insert(trigger.clone(), now).is_some_and(|before| now.duration_since(before) < DEBOUNCE)
    }
}

pub fn start_devices(app: &tauri::AppHandle) -> anyhow::Result<()> {
    let api = Arc::new(hidapi::SharedApi::default());
    midi::start(app.clone())?;
    streamdeck::start(app.clone(), api.clone())?;
    hid::start(app.clone(), api)
}

pub fn source_of(trigger: &InputTrigger) -> String {
    match trigger {
        InputTrigger::Key { .. } => "keyboard".into(),
        InputTrigger::Midi { .. } => "MIDI".into(),
        InputTrigger::StreamDeck { button } => format!("Stream Deck key {}", button + 1),
        InputTrigger::Hid { name, .. } => format!("USB device {name}"),
    }
}

pub fn triggered(app: &tauri::AppHandle, trigger: InputTrigger) {
    let input = app.state::<InputState>();
    let learning = input.learning.lock().ok().and_then(|mut learning| learning.take_if(|since| since.elapsed() < LEARN_TIMEOUT).map(|_| ()));
    if learning.is_some() {
        let _ = app.emit_to("main", "input:learned", &trigger);
        return;
    }
    if input.repeated(&trigger, Instant::now()) {
        log::debug!("Ignored a repeated press of {trigger:?}");
        return;
    }
    let action = input.bindings.read().ok().and_then(|b| b.action_for(&trigger).cloned());
    match action {
        Some(action) => {
            let _ = app.state::<Dispatcher>().act(action, &Origin::local(source_of(&trigger)));
        }
        None => log::debug!("Unbound input {trigger:?}"),
    }
}

#[tauri::command]
pub fn get_input_bindings(input: tauri::State<InputState>) -> Result<InputBindings, String> {
    input.bindings.read().map(|b| b.clone()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_input_bindings(app: tauri::AppHandle, input: tauri::State<InputState>, bindings: InputBindings) -> Result<(), String> {
    bindings.validate()?;
    write_atomic(&input.path, &bindings).map_err(|e| format!("Saving input bindings: {e}"))?;
    *input.bindings.write().map_err(|e| e.to_string())? = bindings.clone();
    app.emit("input:bindings", bindings).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reset_input_bindings(app: tauri::AppHandle, input: tauri::State<InputState>) -> Result<(), String> {
    set_input_bindings(app, input, InputBindings::default())
}

#[tauri::command]
pub fn learn_input(input: tauri::State<InputState>, learning: bool) -> Result<(), String> {
    *input.learning.lock().map_err(|e| e.to_string())? = learning.then(Instant::now);
    Ok(())
}

#[tauri::command]
pub fn get_input_devices(input: tauri::State<InputState>) -> Result<InputDevices, String> {
    input.devices.lock().map(|d| d.clone()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_hid_enabled(config: tauri::State<crate::settings::ConfigStore>) -> bool {
    config.get().hid_enabled
}

#[tauri::command]
pub fn set_hid_enabled(config: tauri::State<crate::settings::ConfigStore>, enabled: bool) -> Result<(), String> {
    config.update(|c| c.hid_enabled = enabled).map(|_| ())
}

#[tauri::command]
pub fn trigger_action(actions: tauri::State<Dispatcher>, action: Action) -> Result<bool, String> {
    actions.act(action, &Origin::local("keyboard"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_repeated_within_a_blink_is_ignored() {
        let (state, _) = InputState::load(&std::env::temp_dir().join(format!("palto-input-{}", std::process::id())), 0);
        let trigger = InputTrigger::StreamDeck { button: 1 };
        let now = Instant::now();
        assert!(!state.repeated(&trigger, now));
        assert!(state.repeated(&trigger, now + Duration::from_millis(20)), "a bouncing clicker");
        assert!(!state.repeated(&trigger, now + Duration::from_millis(400)));
        assert!(!state.repeated(&InputTrigger::StreamDeck { button: 2 }, now + Duration::from_millis(401)), "another button");
    }

    #[test]
    fn triggers_name_where_they_came_from() {
        assert_eq!(source_of(&InputTrigger::StreamDeck { button: 0 }), "Stream Deck key 1");
        assert_eq!(source_of(&InputTrigger::Hid { name: "1a2b:3c4d".into(), report: "00".into() }), "USB device 1a2b:3c4d");
    }
}
