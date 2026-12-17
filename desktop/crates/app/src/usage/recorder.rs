use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use core_engine::EngineSnapshot;
use tauri::Manager;

use super::tracker::Tracker;
use crate::settings::OutputState;
use crate::Db;

const LOOK_EVERY: Duration = Duration::from_secs(1);

pub fn start(app: tauri::AppHandle, db: Db, snapshot: Arc<RwLock<EngineSnapshot>>, shutting_down: Arc<AtomicBool>) -> std::io::Result<()> {
    std::thread::Builder::new().name("song-usage".into()).spawn(move || {
        let mut tracker = Tracker::default();
        while !shutting_down.load(Ordering::Acquire) {
            std::thread::sleep(LOOK_EVERY);
            let logging = app.try_state::<OutputState>().and_then(|state| state.config.lock().ok().map(|c| c.credit.log_usage)).unwrap_or(true);
            if !logging {
                tracker.forget();
                continue;
            }
            let Some(record) = tracker.observe(&snapshot.read().expect("snapshot lock poisoned"), crate::now_ms()) else { continue };
            match db.lock().and_then(|repo| repo.record_usage(&record)) {
                Ok(true) => log::info!("Noted {} in the song usage log", record.title),
                Ok(false) => {}
                Err(e) => log::warn!("Noting {} in the song usage log: {e:#}", record.title),
            }
        }
    })?;
    Ok(())
}
