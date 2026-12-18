use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

use crate::library::fonts::{self, UploadedFont};

use super::*;

#[derive(serde::Serialize)]
pub struct FontList {
    pub families: Vec<String>,
    pub uploaded: Vec<UploadedFont>,
}

#[tauri::command]
pub async fn list_fonts(app: tauri::AppHandle) -> Result<FontList, String> {
    let dir = app.state::<DataDir>().0.clone();
    let fonts = app.state::<crate::output::NativeOutputs>().fonts();
    tauri::async_runtime::spawn_blocking(move || FontList { families: fonts.map(|f| f.families()).unwrap_or_default(), uploaded: fonts::list(&dir) })
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn upload_font(app: tauri::AppHandle) -> Result<Option<UploadedFont>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog().file().set_title("Add a font").add_filter("Fonts", &render_engine::FONT_EXTENSIONS).pick_file(move |file| { let _ = sender.send(file); });
    let Some(file) = receiver.await.map_err(|e| e.to_string())? else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    let dir = app.state::<DataDir>().0.clone();
    let (font, bytes) = tauri::async_runtime::spawn_blocking(move || fonts::add(&dir, &path)).await.map_err(|e| e.to_string())??;
    if let Some(loaded) = app.state::<crate::output::NativeOutputs>().fonts() {
        loaded.add_font(bytes);
    }
    Ok(Some(font))
}

#[tauri::command]
pub async fn remove_font(app: tauri::AppHandle, file: String) -> Result<(), String> {
    let dir = app.state::<DataDir>().0.clone();
    let families = tauri::async_runtime::spawn_blocking(move || fonts::remove(&dir, &file)).await.map_err(|e| e.to_string())??;
    if let Some(loaded) = app.state::<crate::output::NativeOutputs>().fonts() {
        families.iter().for_each(|family| loaded.remove_family(family));
    }
    Ok(())
}

#[tauri::command]
pub async fn read_font(app: tauri::AppHandle, file: String) -> Result<tauri::ipc::Response, String> {
    let dir = app.state::<DataDir>().0.clone();
    let bytes = tauri::async_runtime::spawn_blocking(move || fonts::read(&dir, &file)).await.map_err(|e| e.to_string())??;
    Ok(tauri::ipc::Response::new(bytes))
}
