use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

use crate::library::watch::{clean_folders, pending_files, Seen};
use crate::settings::ConfigStore;

use super::*;

#[derive(serde::Serialize)]
pub struct WatchScan {
    imported: usize,
    folders: usize,
    relinked: usize,
    unreachable: Vec<String>,
}

#[tauri::command]
pub fn get_watch_folders(config: tauri::State<ConfigStore>) -> Vec<String> {
    config.get().watch_folders
}

#[tauri::command]
pub async fn add_watch_folder(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog().file().set_title("Choose a folder to watch for new media").pick_folder(move |folder| {
        let _ = sender.send(folder);
    });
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
    let data_dir = app.state::<DataDir>().0.clone();
    let mut scan = WatchScan { imported: 0, folders: folders.len(), relinked: 0, unreachable: Vec::new() };
    let mut seen = Seen::load(&data_dir);
    let mut reachable = Vec::new();
    for folder in folders {
        let path = std::path::PathBuf::from(&folder);
        if !path.is_dir() {
            scan.unreachable.push(folder);
            continue;
        }
        let known = seen.clone();
        let files = tauri::async_runtime::spawn_blocking({
            let path = path.clone();
            move || pending_files(&path, &known, |p| media_kind_of(p).is_some())
        })
        .await
        .map_err(|e| e.to_string())?;
        reachable.push(path);
        for (file, key) in files {
            let Some(kind) = media_kind_of(&file) else { continue };
            let title = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Untitled".into());
            match import_into_library(&app, file).await {
                Ok(copy) => {
                    add_media(&app, title, kind, copy)?;
                    scan.imported += 1;
                    seen.insert(key);
                }
                Err(e) => log::warn!("Watched folder import skipped: {e}"),
            }
        }
    }
    if let Err(e) = seen.save() {
        log::warn!("Saving the watched-files list: {e}");
    }
    scan.relinked = relink_from(&app, reachable).await?;
    if scan.imported > 0 || scan.relinked > 0 {
        log::info!("Watched folders: {} new files, {} missing files found again", scan.imported, scan.relinked);
    }
    Ok(scan)
}

async fn relink_from(app: &tauri::AppHandle, folders: Vec<std::path::PathBuf>) -> Result<usize, String> {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut missing: Vec<String> = list_missing_media(app.state(), app.state())?.into_iter().map(|m| m.path).collect();
        let mut found = std::collections::BTreeMap::new();
        for folder in folders {
            if missing.is_empty() {
                break;
            }
            let hits = crate::library::search(&folder, &missing);
            missing.retain(|path| !hits.contains_key(path));
            found.extend(hits);
        }
        relink_everywhere(&app, &found).map_err(|e| format!("Relinking media: {e:#}"))?;
        Ok(found.len())
    })
    .await
    .map_err(|e| e.to_string())?
}
