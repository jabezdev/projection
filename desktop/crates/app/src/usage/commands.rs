use persistence::UsageReport;
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

use super::csv::{day, report_csv};
use crate::AppState;

#[tauri::command]
pub fn song_usage_report(state: tauri::State<AppState>, from_ms: i64, to_ms: i64) -> Result<UsageReport, String> {
    state.db.lock().and_then(|repo| repo.usage_report(from_ms, to_ms)).map_err(|e| format!("Reading the song usage log: {e:#}"))
}

#[tauri::command]
pub fn clear_song_usage(state: tauri::State<AppState>, from_ms: i64, to_ms: i64) -> Result<usize, String> {
    state.db.lock().and_then(|repo| repo.clear_usage(from_ms, to_ms)).map_err(|e| format!("Clearing the song usage log: {e:#}"))
}

#[tauri::command]
pub async fn export_song_usage(app: tauri::AppHandle, from_ms: i64, to_ms: i64, only_ccli: bool) -> Result<Option<String>, String> {
    let report = song_usage_report(app.state::<AppState>(), from_ms, to_ms)?;
    let (sender, receiver) = tokio::sync::oneshot::channel();
    let name = format!("song-usage-{}-to-{}.csv", day(from_ms), day(to_ms - 1));
    app.dialog().file().set_title("Save song usage report").add_filter("CSV file", &["csv"]).set_file_name(name).save_file(move |file| { let _ = sender.send(file); });
    let Some(file) = receiver.await.map_err(|e| e.to_string())? else { return Ok(None) };
    let dest = file.into_path().map_err(|e| e.to_string())?;
    let csv = report_csv(&report.songs, only_ccli, day);
    tauri::async_runtime::spawn_blocking(move || {
        std::fs::write(&dest, csv).map_err(|e| format!("Saving {}: {e}", dest.display()))?;
        log::info!("Exported the song usage report to {}", dest.display());
        Ok(Some(dest.to_string_lossy().into_owned()))
    }).await.map_err(|e| e.to_string())?
}
