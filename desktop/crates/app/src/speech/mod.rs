mod ai;
mod capture;
mod commands;
mod downloads;
mod effects;
mod http;
mod listen;
mod scene;
mod server;
mod speak;
mod state;

pub use commands::*;
pub use state::SpeechState;

pub(crate) fn shutdown<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    use tauri::Manager;
    if let Some(state) = app.try_state::<SpeechState>() {
        state.stop_all();
    }
}
