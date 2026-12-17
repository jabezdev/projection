use crate::system::service_check::{self, Check};

#[tauri::command]
pub async fn check_service(app: tauri::AppHandle, full: bool) -> Result<Check, String> {
    tauri::async_runtime::spawn_blocking(move || service_check::run(&app, full)).await.map_err(|e| e.to_string())
}
