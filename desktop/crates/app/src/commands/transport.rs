use core_engine::{EngineCommand, EngineSnapshot};

use crate::AppState;

#[tauri::command]
pub fn play(state: tauri::State<AppState>) -> Result<(), String> {
    state.live(EngineCommand::Play)
}

#[tauri::command]
pub fn pause(state: tauri::State<AppState>) -> Result<(), String> {
    state.live(EngineCommand::Pause)
}

#[tauri::command]
pub fn stop(state: tauri::State<AppState>) -> Result<(), String> {
    state.live(EngineCommand::Stop)
}

#[tauri::command]
pub fn set_active_text(state: tauri::State<AppState>, text: String) -> Result<(), String> {
    state.live(EngineCommand::SetActiveText { text })
}

#[tauri::command]
pub fn set_display(state: tauri::State<AppState>, display: protocol::DisplayMode) -> Result<(), String> {
    state.live(EngineCommand::SetDisplay { display })
}

#[tauri::command]
pub fn set_background(state: tauri::State<AppState>, path: String) -> Result<(), String> {
    state.live(EngineCommand::SetBackground { path })
}

#[tauri::command]
pub fn nav_next(state: tauri::State<AppState>) -> Result<(), String> {
    state.live(EngineCommand::Next)
}

#[tauri::command]
pub fn nav_prev(state: tauri::State<AppState>) -> Result<(), String> {
    state.live(EngineCommand::Prev)
}

#[tauri::command]
pub fn cue(state: tauri::State<AppState>, item_id: String, index: u32) -> Result<(), String> {
    state.live(EngineCommand::Cue { item_id, index })
}

#[tauri::command]
pub fn engine_command(state: tauri::State<AppState>, command: EngineCommand) -> Result<(), String> {
    state.live(command)
}

#[tauri::command]
pub fn go_to_item(state: tauri::State<AppState>, item_id: String) -> Result<(), String> {
    state.live(EngineCommand::GoToItem { item_id })
}

#[tauri::command]
pub fn go_to_step(state: tauri::State<AppState>, index: u32) -> Result<(), String> {
    state.live(EngineCommand::GoToStep { index })
}

#[tauri::command]
pub fn seek(state: tauri::State<AppState>, time_ms: i64) -> Result<(), String> {
    state.live(EngineCommand::Seek { time_ms })
}

#[tauri::command]
pub fn get_engine_snapshot(state: tauri::State<AppState>) -> EngineSnapshot {
    state.snapshot.read().expect("snapshot lock poisoned").clone()
}
