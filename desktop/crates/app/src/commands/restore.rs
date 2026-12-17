use tauri::Manager;

use super::dialogs::open_file;
use super::DataDir;
use crate::output::displays::OutputRoutes;

pub fn restart(app: &tauri::AppHandle) -> Result<(), String> {
    if app.try_state::<OutputRoutes>().is_some_and(|routes| routes.any_shown()) {
        return Err("Hide the outputs first: PALTO never restarts during a service.".into());
    }
    crate::shutdown_native(app);
    app.restart()
}

#[tauri::command]
pub async fn stage_backup_restore(app: tauri::AppHandle) -> Result<Option<interchange::StagedRestore>, String> {
    let Some(path) = open_file(&app, "Restore a backup", &[("PALTO backup", ["zip"].as_slice())]).await? else { return Ok(None) };
    let data_dir = app.state::<DataDir>().0.clone();
    tauri::async_runtime::spawn_blocking(move || interchange::stage_restore(&path, &data_dir, persistence::SCHEMA_VERSION).map(Some).map_err(|e| format!("{e:#}")))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn cancel_backup_restore(data: tauri::State<DataDir>) {
    interchange::cancel_restore(&data.0);
}

#[tauri::command]
pub fn finish_backup_restore(app: tauri::AppHandle) -> Result<(), String> {
    if !interchange::restore_staged(&app.state::<DataDir>().0) {
        return Err("No backup is waiting to be restored.".into());
    }
    restart(&app)
}

#[tauri::command]
pub fn restart_app(app: tauri::AppHandle) -> Result<(), String> {
    restart(&app)
}
