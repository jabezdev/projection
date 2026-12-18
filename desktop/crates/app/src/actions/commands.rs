use protocol::{Action, ActionInfo, Macro, Origin};

use super::log::LogEntry;
use super::Dispatcher;

#[tauri::command]
pub fn run_action(actions: tauri::State<Dispatcher>, action: Action, source: Option<String>) -> Result<bool, String> {
    actions.act(action, &Origin::local(source.unwrap_or_else(|| "operator window".into())))
}

#[tauri::command]
pub fn get_action_catalog() -> Vec<ActionInfo> {
    protocol::action_catalog()
}

#[tauri::command]
pub fn get_action_log(actions: tauri::State<Dispatcher>, limit: Option<usize>) -> Vec<LogEntry> {
    actions.latest(limit.unwrap_or(200).min(750))
}

#[tauri::command]
pub fn export_action_log(actions: tauri::State<Dispatcher>) -> Result<String, String> {
    let folder = crate::system::logging::logs_dir();
    std::fs::create_dir_all(&folder).map_err(|e| format!("Cannot write to {}: {e}", folder.display()))?;
    let path = folder.join(format!("actions-{}.json", crate::now_ms()));
    let text = serde_json::to_string_pretty(&actions.latest(750)).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("Cannot write {}: {e}", path.display()))?;
    Ok(path.display().to_string())
}

#[tauri::command]
pub fn get_macros(actions: tauri::State<Dispatcher>) -> Vec<Macro> {
    actions.macro_list()
}

#[tauri::command]
pub fn save_macros(actions: tauri::State<Dispatcher>, macros: Vec<Macro>) -> Result<Vec<Macro>, String> {
    actions.save_macros(macros)
}
