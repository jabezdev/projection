use serde::Serialize;
use tauri::Manager;

use super::dialogs::open_folder;
use super::DataDir;
use crate::AppState;

pub struct DataLocation {
    pub default_dir: std::path::PathBuf,
    pub source: interchange::LocationSource,
}

#[derive(Serialize)]
pub struct DataFolder {
    dir: String,
    default_dir: String,
    source: &'static str,
}

#[derive(Serialize)]
pub struct DataMoved {
    from: String,
    to: String,
    files: usize,
    bytes: u64,
}

fn source_name(source: interchange::LocationSource) -> &'static str {
    match source {
        interchange::LocationSource::Environment => "environment",
        interchange::LocationSource::Portable => "portable",
        interchange::LocationSource::Chosen => "chosen",
        interchange::LocationSource::Default => "default",
    }
}

#[tauri::command]
pub fn get_data_folder(data: tauri::State<DataDir>, location: tauri::State<DataLocation>) -> DataFolder {
    DataFolder { dir: data.0.to_string_lossy().into_owned(), default_dir: location.default_dir.to_string_lossy().into_owned(), source: source_name(location.source) }
}

#[tauri::command]
pub async fn change_data_folder(app: tauri::AppHandle) -> Result<Option<DataMoved>, String> {
    let source = app.state::<DataLocation>().source;
    match source {
        interchange::LocationSource::Portable => return Err("This is a portable copy of PALTO: its data always stays in the PALTO-data folder next to the program.".into()),
        interchange::LocationSource::Environment => return Err("The data folder is set by the PALTO_DATA_DIR environment variable on this computer. Remove it to choose a folder here.".into()),
        _ => {}
    }
    let Some(chosen) = open_folder(&app, "Choose the new data folder").await? else { return Ok(None) };
    tauri::async_runtime::spawn_blocking(move || {
        let from = app.state::<DataDir>().0.clone();
        let default_dir = app.state::<DataLocation>().default_dir.clone();
        let db = app.state::<AppState>().db.clone();
        let moved = interchange::move_data(&from, &chosen, |dest| db.lock()?.backup_to(dest)).map_err(|e| format!("{e:#}"))?;
        interchange::write_pointer(&default_dir, &chosen).map_err(|e| format!("The files were copied, but PALTO could not remember the new folder: {e:#}"))?;
        log::info!("Copied the data folder from {} to {}", from.display(), chosen.display());
        Ok(Some(DataMoved { from: from.to_string_lossy().into_owned(), to: chosen.to_string_lossy().into_owned(), files: moved.files, bytes: moved.bytes }))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn open_data_folder(data: tauri::State<DataDir>) -> Result<(), String> {
    super::reveal(&data.0)
}
