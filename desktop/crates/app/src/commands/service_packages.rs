use serde::Serialize;
use tauri::Manager;

use super::dialogs::{open_file, save_file};
use super::DataDir;
use crate::library::packages;
use crate::{now_ms, AppState};

const EXTENSIONS: [&str; 1] = ["paltoservice"];

#[derive(Serialize)]
pub struct PackageExported {
    path: String,
    songs: usize,
    media: usize,
    missing: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageImported {
    service_id: String,
    title: String,
    songs_added: usize,
    songs_reused: usize,
    media_added: usize,
    media_reused: usize,
    media_missing: Vec<String>,
}

#[tauri::command]
pub async fn export_service_package(app: tauri::AppHandle, service_id: String, include_media: bool) -> Result<Option<PackageExported>, String> {
    let title = app.state::<AppState>().db.lock().map_err(|e| e.to_string())?.service(&service_id).map_err(|e| e.to_string())?.map(|s| s.title).ok_or("That service no longer exists.")?;
    let name = format!("{}.paltoservice", interchange::safe_name(&title));
    let Some(dest) = save_file(&app, "Export service package", &name, &[("PALTO service", EXTENSIONS.as_slice())]).await? else { return Ok(None) };
    tauri::async_runtime::spawn_blocking(move || {
        let themes = app.state::<AppState>().snapshot.read().map(|s| s.themes.clone()).map_err(|e| e.to_string())?;
        let db = app.state::<AppState>().db.clone();
        let db = db.lock().map_err(|e| e.to_string())?;
        let created = chrono::Local::now().to_rfc3339();
        let summary = packages::export(&db, &themes, &service_id, include_media, &dest, &created).map_err(|e| format!("Exporting the service failed: {e:#}"))?;
        log::info!("Exported a service package to {}", dest.display());
        Ok(Some(PackageExported { path: dest.to_string_lossy().into_owned(), songs: summary.songs, media: summary.media, missing: summary.missing }))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn import_service_package(app: tauri::AppHandle) -> Result<Option<PackageImported>, String> {
    let Some(path) = open_file(&app, "Import service package", &[("PALTO service", EXTENSIONS.as_slice())]).await? else { return Ok(None) };
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let themes = state.snapshot.read().map(|s| s.themes.clone()).map_err(|e| e.to_string())?;
        let data_dir = app.state::<DataDir>().0.clone();
        let report = {
            let db = state.db.lock().map_err(|e| e.to_string())?;
            packages::import(&db, &themes, &data_dir, &path, now_ms()).map_err(|e| format!("{e:#}"))?
        };
        for theme in report.themes {
            state.send(core_engine::EngineCommand::SaveTheme { theme })?;
        }
        log::info!("Imported the service package {}", path.display());
        Ok(Some(PackageImported { service_id: report.service_id, title: report.title, songs_added: report.songs_added, songs_reused: report.songs_reused, media_added: report.media_added, media_reused: report.media_reused, media_missing: report.media_missing }))
    })
    .await
    .map_err(|e| e.to_string())?
}
