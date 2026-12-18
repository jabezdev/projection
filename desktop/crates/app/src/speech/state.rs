use std::path::PathBuf;
use std::process::Child;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use serde::Serialize;
use speech::settings::{SpeechSettings, FILENAME};
use tauri::{Emitter, Manager};

use crate::settings::{load_or_set_aside, write_atomic};

pub const STATUS_EVENT: &str = "speech:status";
const MAX_SUGGESTIONS: usize = 3;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    pub id: u64,
    pub reference: String,
    pub confidence: f32,
    pub complete: bool,
}

#[derive(Debug, Clone, Serialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub listening: bool,
    pub starting: bool,
    pub heard: String,
    pub error: Option<String>,
    pub suggestions: Vec<Suggestion>,
    pub speaking: bool,
}

pub struct Session {
    pub stop: Arc<AtomicBool>,
}

pub struct SpeechState {
    settings: RwLock<SpeechSettings>,
    path: PathBuf,
    pub models: PathBuf,
    status: Mutex<Status>,
    session: Mutex<Option<Session>>,
    pub download_stop: Arc<AtomicBool>,
    pub speaking: Mutex<Option<Child>>,
    next_id: Mutex<u64>,
}

impl SpeechState {
    pub fn load(dir: &std::path::Path, now_ms: i64) -> (Self, Option<PathBuf>) {
        let path = dir.join(FILENAME);
        let loaded = load_or_set_aside::<SpeechSettings>(&path, now_ms);
        let models = dir.join("models").join("speech");
        let state = Self {
            settings: RwLock::new(loaded.value),
            path,
            models,
            status: Mutex::default(),
            session: Mutex::default(),
            download_stop: Arc::default(),
            speaking: Mutex::default(),
            next_id: Mutex::new(1),
        };
        (state, loaded.set_aside)
    }

    pub fn settings(&self) -> SpeechSettings {
        self.settings.read().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn save(&self, mut settings: SpeechSettings) -> Result<SpeechSettings, String> {
        settings.validate()?;
        write_atomic(&self.path, &settings).map_err(|e| format!("Saving the speech settings: {e}"))?;
        *self.settings.write().map_err(|e| e.to_string())? = settings.clone();
        Ok(settings)
    }

    pub fn status(&self) -> Status {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn update(&self, app: &tauri::AppHandle, change: impl FnOnce(&mut Status)) {
        let snapshot = {
            let Ok(mut status) = self.status.lock() else { return };
            let before = status.clone();
            change(&mut status);
            if *status == before {
                return;
            }
            status.clone()
        };
        let _ = app.emit_to("main", STATUS_EVENT, snapshot);
    }

    pub fn next_id(&self) -> u64 {
        self.next_id.lock().map(|mut id| { *id += 1; *id }).unwrap_or(0)
    }

    pub fn suggest(&self, app: &tauri::AppHandle, reference: String, confidence: f32, complete: bool) {
        let id = self.next_id();
        self.update(app, |status| {
            status.suggestions.retain(|s| s.reference != reference);
            status.suggestions.push(Suggestion { id, reference, confidence, complete });
            let extra = status.suggestions.len().saturating_sub(MAX_SUGGESTIONS);
            status.suggestions.drain(..extra);
        });
    }

    pub fn begin(&self, session: Session) -> bool {
        let Ok(mut current) = self.session.lock() else { return false };
        if current.is_some() {
            return false;
        }
        *current = Some(session);
        true
    }

    pub fn end(&self) {
        if let Some(session) = self.session.lock().ok().and_then(|mut s| s.take()) {
            session.stop.store(true, Ordering::Release);
        }
    }

    pub fn stop_all(&self) {
        self.end();
        self.download_stop.store(true, Ordering::Release);
        if let Some(mut child) = self.speaking.lock().ok().and_then(|mut s| s.take()) {
            let _ = child.kill();
        }
    }
}

pub fn state(app: &tauri::AppHandle) -> tauri::State<'_, SpeechState> {
    app.state::<SpeechState>()
}
