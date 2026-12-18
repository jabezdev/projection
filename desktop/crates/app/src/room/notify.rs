use std::sync::Arc;

use room::Room;
use tauri::Emitter;
use tokio::sync::watch;

pub const EVENT: &str = "room:changed";

pub fn start(app: tauri::AppHandle, room: Arc<Room>, mut shutdown: watch::Receiver<bool>) {
    tauri::async_runtime::spawn(async move {
        let mut changes = room.subscribe();
        let mut last = room.summary();
        let _ = app.emit(EVENT, &last);
        loop {
            tokio::select! {
                _ = shutdown.changed() => return,
                changed = changes.changed() => {
                    if changed.is_err() {
                        return;
                    }
                }
            }
            let now = room.summary();
            if now != last {
                let _ = app.emit(EVENT, &now);
                last = now;
            }
        }
    });
}
