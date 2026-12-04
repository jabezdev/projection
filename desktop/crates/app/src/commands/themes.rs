use protocol::model::{new_id, Theme};
use protocol::EngineCommand;

use crate::AppState;

pub(super) fn current(state: &AppState) -> Result<Vec<Theme>, String> {
    Ok(state.snapshot.read().map_err(|e| e.to_string())?.themes.clone())
}

#[tauri::command]
pub fn list_themes(state: tauri::State<AppState>) -> Result<Vec<Theme>, String> {
    current(&state)
}

#[tauri::command]
pub fn save_theme(state: tauri::State<AppState>, theme: Theme) -> Result<Theme, String> {
    let id = if theme.id.trim().is_empty() { new_id() } else { theme.id.clone() };
    let name = Some(theme.name.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| "Theme".into());
    let theme = Theme { id, name, ..theme };
    state.send(EngineCommand::SaveTheme { theme: theme.clone() })?;
    Ok(theme)
}

#[tauri::command]
pub fn delete_theme(state: tauri::State<AppState>, theme_id: String) -> Result<(), String> {
    state.send(EngineCommand::DeleteTheme { theme_id })
}
