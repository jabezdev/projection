use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

use crate::library::watch::{clean_folders, pending_files};
use crate::settings::ConfigStore;

use super::*;

#[derive(serde::Serialize)]
pub struct WatchScan { imported: usize, folders: usize, unreachable: Vec<String> }

#[tauri::command]
pub fn get_watch_folders(config: tauri::State<ConfigStore>) -> Vec<String> {
    config.get().watch_folders
}

#[tauri::command]
pub async fn add_watch_folder(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog().file().set_title("Choose a folder to watch for new media").pick_folder(move |folder| { let _ = sender.send(folder); });
    let config = app.state::<ConfigStore>();
    let Some(folder) = receiver.await.map_err(|e| e.to_string())? else { return Ok(config.get().watch_folders) };
    let folder = folder.into_path().map_err(|e| e.to_string())?.to_string_lossy().into_owned();
    config.update(|c| c.watch_folders = clean_folders([c.watch_folders.clone(), vec![folder]].concat())).map(|c| c.watch_folders)
}

#[tauri::command]
pub fn remove_watch_folder(config: tauri::State<ConfigStore>, folder: String) -> Result<Vec<String>, String> {
    config.update(|c| c.watch_folders.retain(|f| *f != folder)).map(|c| c.watch_folders)
}

#[tauri::command]
pub async fn scan_watch_folders(app: tauri::AppHandle) -> Result<WatchScan, String> {
    let folders = app.state::<ConfigStore>().get().watch_folders;
    let media_folder = app.state::<DataDir>().0.join(crate::library::MEDIA_FOLDER);
    let mut scan = WatchScan { imported: 0, folders: folders.len(), unreachable: Vec::new() };
    for folder in folders {
        let path = std::path::PathBuf::from(&folder);
        if !path.is_dir() {
            scan.unreachable.push(folder);
            continue;
        }
        let library = media_folder.clone();
        let files = tauri::async_runtime::spawn_blocking(move || pending_files(&path, &library, |p| media_kind_of(p).is_some()))
            .await.map_err(|e| e.to_string())?;
        for file in files {
            let Some(kind) = media_kind_of(&file) else { continue };
            let title = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Untitled".into());
            match import_into_library(&app, file).await {
                Ok(copy) => { add_media(&app, title, kind, copy)?; scan.imported += 1; }
                Err(e) => log::warn!("Watched folder import skipped: {e}"),
            }
        }
    }
    if scan.imported > 0 {
        log::info!("Imported {} new files from {} watched folders", scan.imported, scan.folders);
    }
    Ok(scan)
}
