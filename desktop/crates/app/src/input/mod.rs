pub mod midi;
pub mod streamdeck;

use std::path::PathBuf;
use std::sync::{Mutex, RwLock};
use std::time::{Duration, Instant};

use protocol::{DisplayMode, EngineCommand, InputAction, InputBindings, InputTrigger, Layer, MediaAction};
use tauri::{Emitter, Manager};

use crate::settings::{load_or_set_aside, write_atomic};
use crate::AppState;

pub const FILENAME: &str = "input-bindings.json";
const LEARN_TIMEOUT: Duration = Duration::from_secs(30);

pub struct InputState {
    bindings: RwLock<InputBindings>,
    path: PathBuf,
    learning: Mutex<Option<Instant>>,
    devices: Mutex<InputDevices>,
}

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct InputDevices {
    pub midi: Vec<String>,
    pub stream_decks: Vec<String>,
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
        let state = Self { bindings: RwLock::new(loaded.value), path, learning: Mutex::default(), devices: Mutex::default() };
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
}

pub fn commands(action: InputAction, display: DisplayMode, frozen: bool, playing: Option<bool>) -> Vec<EngineCommand> {
    let toggle = |mode: DisplayMode| EngineCommand::SetDisplay { display: if display == mode { DisplayMode::Live } else { mode } };
    match action {
        InputAction::Next => vec![EngineCommand::Next],
        InputAction::Previous => vec![EngineCommand::Prev],
        InputAction::NextItem => vec![EngineCommand::NextItem],
        InputAction::PreviousItem => vec![EngineCommand::PrevItem],
        InputAction::Live => vec![EngineCommand::SetDisplay { display: DisplayMode::Live }],
        InputAction::Black => vec![EngineCommand::ToggleBlack],
        InputAction::Clear => vec![EngineCommand::ClearLayer { layer: Layer::Slide }],
        InputAction::Logo => vec![toggle(DisplayMode::Logo)],
        InputAction::PlayPause => match playing {
            Some(true) => vec![EngineCommand::Media { session_id: None, action: MediaAction::Pause }],
            Some(false) => vec![EngineCommand::Media { session_id: None, action: MediaAction::Play }],
            None => Vec::new(),
        },
        InputAction::Stop => playing.map(|_| vec![EngineCommand::Media { session_id: None, action: MediaAction::Stop }]).unwrap_or_default(),
        InputAction::ClearAll => vec![EngineCommand::ClearAll],
        InputAction::ClearSlide => vec![EngineCommand::ClearLayer { layer: Layer::Slide }],
        InputAction::ClearBackground => vec![EngineCommand::ClearLayer { layer: Layer::Background }],
        InputAction::ClearAudio => vec![EngineCommand::ClearLayer { layer: Layer::Audio }],
        InputAction::ClearMessages => vec![EngineCommand::ClearLayer { layer: Layer::Messages }],
        InputAction::ClearGraphics => vec![EngineCommand::ClearLayer { layer: Layer::Graphics }],
        InputAction::RestoreClears => vec![EngineCommand::RestoreClears],
        InputAction::Freeze => vec![EngineCommand::SetFrozen { frozen: !frozen }],
        InputAction::ObsStartStream
        | InputAction::ObsStopStream
        | InputAction::ObsStartRecording
        | InputAction::ObsStopRecording
        | InputAction::ProjectorsOn
        | InputAction::ProjectorsOff
        | InputAction::ProjectorsBlank
        | InputAction::ProjectorsUnblank
        | InputAction::AtemCut
        | InputAction::AtemAuto
        | InputAction::LightsOff => Vec::new(),
    }
}

pub fn perform(app: &tauri::AppHandle, action: InputAction) -> Result<(), String> {
    if let Some(gear_action) = crate::gear::action(action) {
        app.state::<crate::gear::GearState>().gear.act(gear_action);
        return Ok(());
    }
    let state = app.state::<AppState>();
    let (display, frozen, playing) = {
        let snapshot = state.snapshot.read().map_err(|_| "snapshot lock poisoned")?;
        (snapshot.program_state.display, snapshot.program_state.frozen, snapshot.playback.as_ref().map(|p| !p.paused))
    };
    for command in commands(action, display, frozen, playing) {
        state.send(command)?;
    }
    Ok(())
}

pub fn triggered(app: &tauri::AppHandle, trigger: InputTrigger) {
    let input = app.state::<InputState>();
    let learning = input.learning.lock().ok().and_then(|mut learning| learning.take_if(|since| since.elapsed() < LEARN_TIMEOUT).map(|_| ()));
    if learning.is_some() {
        let _ = app.emit_to("main", "input:learned", &trigger);
        return;
    }
    let action = input.bindings.read().ok().and_then(|b| b.action_for(&trigger));
    match action {
        Some(action) => {
            log::debug!("{trigger:?} → {action:?}");
            if let Err(e) = perform(app, action) {
                log::warn!("Input {action:?}: {e}");
            }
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
pub fn trigger_action(app: tauri::AppHandle, action: InputAction) -> Result<(), String> {
    perform(&app, action)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_clear_and_logo_toggle_back_to_live() {
        assert!(matches!(commands(InputAction::Black, DisplayMode::Live, false, None).as_slice(), [EngineCommand::ToggleBlack]));
        assert!(matches!(commands(InputAction::Logo, DisplayMode::Black, false, None).as_slice(), [EngineCommand::SetDisplay { display: DisplayMode::Logo }]));
    }

    #[test]
    fn play_pause_follows_the_transport_and_needs_media() {
        assert!(matches!(commands(InputAction::PlayPause, DisplayMode::Live, false, Some(true)).as_slice(), [EngineCommand::Media { action: MediaAction::Pause, .. }]));
        assert!(matches!(commands(InputAction::PlayPause, DisplayMode::Live, false, Some(false)).as_slice(), [EngineCommand::Media { action: MediaAction::Play, .. }]));
        assert!(commands(InputAction::PlayPause, DisplayMode::Live, false, None).is_empty());
        assert!(commands(InputAction::Stop, DisplayMode::Live, false, None).is_empty());
    }
}
