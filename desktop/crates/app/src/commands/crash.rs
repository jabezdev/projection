use serde::Serialize;

use crate::settings::ConfigStore;
use crate::system::crash::{self, ALWAYS, ASK, NEVER};
use crate::system::logging::logs_dir;

#[derive(Serialize)]
pub struct CrashReport {
    id: String,
    summary: String,
    text: String,
    created_ms: i64,
}

#[derive(Serialize)]
pub struct CrashState {
    consent: String,
    can_send: bool,
    report: Option<CrashReport>,
}

#[tauri::command]
pub fn get_crash_state(config: tauri::State<ConfigStore>) -> CrashState {
    let report = crash::pending(&logs_dir()).map(|r| CrashReport { summary: r.summary(), text: r.text(), created_ms: r.created_ms, id: r.id });
    CrashState { consent: config.get().crash_reports, can_send: crash::address().is_some(), report }
}

#[tauri::command]
pub fn set_crash_consent(config: tauri::State<ConfigStore>, choice: String) -> Result<(), String> {
    if ![ASK, ALWAYS, NEVER].contains(&choice.as_str()) {
        return Err(format!("Unknown crash report choice {choice}"));
    }
    config.update(|c| c.crash_reports = choice).map(drop)
}

#[tauri::command]
pub async fn send_crash_report(id: String) -> Result<(), String> {
    let url = crash::address().ok_or("No report address is set in this build, so the report stays on this computer. Copy it and send it to whoever supports PALTO.")?;
    let report = crash::all(&logs_dir()).into_iter().find(|r| r.id == id).ok_or("That report is already gone.")?;
    crash::post(&url, &report).await?;
    crash::mark_handled(&logs_dir(), &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn discard_crash_report(id: String) -> Result<(), String> {
    crash::mark_handled(&logs_dir(), &id).map_err(|e| e.to_string())
}
