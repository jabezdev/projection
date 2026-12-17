use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

use crate::startup::StartupNotice;
use crate::AppState;
use crate::system::backup;
use crate::system::logging;

#[derive(Default)]
pub struct StartupWarnings(std::sync::Mutex<Vec<StartupNotice>>);

impl StartupWarnings {
    pub fn new(notices: Vec<StartupNotice>) -> Self {
        Self(std::sync::Mutex::new(notices))
    }

    pub fn push(&self, notice: StartupNotice) {
        if let Ok(mut notices) = self.0.lock() {
            notices.push(notice);
        }
    }
}

#[tauri::command]
pub fn get_startup_warnings(warnings: tauri::State<StartupWarnings>) -> Vec<StartupNotice> {
    warnings.0.lock().map(|notices| notices.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn quit_app(app: tauri::AppHandle) -> Result<(), String> {
    app.state::<crate::startup::quit_guard::QuitGuard>().allow();
    app.get_webview_window("main").ok_or("The control window is missing")?.close().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_logs_folder() -> Result<(), String> {
    let dir = logging::logs_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    reveal(&dir)
}

pub fn reveal(dir: &std::path::Path) -> Result<(), String> {
    let program = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    std::process::Command::new(program).arg(dir).spawn().map(drop).map_err(|e| format!("Cannot open {}: {e}", dir.display()))
}

pub struct DataDir(pub std::path::PathBuf);

#[derive(serde::Serialize)]
pub struct AppInfo { version: &'static str, data_dir: String, last_backup_ms: Option<i64> }

#[tauri::command]
pub fn get_app_info(data: tauri::State<DataDir>) -> AppInfo {
    let last = backup::last_automatic(&data.0).and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok());
    AppInfo { version: env!("CARGO_PKG_VERSION"), data_dir: data.0.to_string_lossy().into_owned(), last_backup_ms: last.map(|d| d.as_millis() as i64) }
}

#[tauri::command]
pub async fn export_backup(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog().file().set_title("Export backup").add_filter("Zip archive", &["zip"]).set_file_name(backup::export_name()).save_file(move |file| { let _ = sender.send(file); });
    let Some(file) = receiver.await.map_err(|e| e.to_string())? else { return Ok(None) };
    let dest = file.into_path().map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        let data_dir = app.state::<DataDir>().0.clone();
        let logo = app.state::<crate::settings::OutputState>().config.lock().map(|c| c.logo_path.clone()).unwrap_or_default();
        let db = app.state::<AppState>().db.clone();
        let db = db.lock().map_err(|e| e.to_string())?;
        backup::write(&db, &data_dir, &logo, &dest).map_err(|e| format!("Backup failed: {e:#}"))?;
        log::info!("Exported a backup to {}", dest.display());
        Ok(Some(dest.to_string_lossy().into_owned()))
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn open_backups_folder(data: tauri::State<DataDir>) -> Result<(), String> {
    let dir = data.0.join(backup::FOLDER);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    reveal(&dir)
}
