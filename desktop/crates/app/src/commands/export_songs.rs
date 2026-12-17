use serde::Serialize;
use tauri::Manager;

use super::dialogs::save_file;
use crate::AppState;

#[derive(Serialize)]
pub struct Exported {
    path: String,
    songs: usize,
}

fn format_of(name: &str) -> Result<interchange::Format, String> {
    interchange::Format::parse(name).ok_or_else(|| format!("Unknown song format {name}"))
}

#[tauri::command]
pub async fn export_songs(app: tauri::AppHandle, ids: Vec<String>, format: String) -> Result<Option<Exported>, String> {
    let format = format_of(&format)?;
    let songs = {
        let db = app.state::<AppState>().db.clone();
        let db = db.lock().map_err(|e| e.to_string())?;
        if ids.is_empty() { db.list_library(false) } else { ids.iter().filter_map(|id| db.song(id).transpose()).collect() }.map_err(|e| e.to_string())?
    };
    if songs.is_empty() {
        return Err("There are no songs to export.".into());
    }
    let single = songs.len() == 1;
    let (name, extension) = if single { (interchange::safe_name(&songs[0].title), format.extension()) } else { ("PALTO songs".to_string(), "zip") };
    let filter_name = if single { "Song file" } else { "Zip archive" };
    let Some(dest) = save_file(&app, "Export songs", &format!("{name}.{extension}"), &[(filter_name, [extension].as_slice())]).await? else { return Ok(None) };
    let (count, shown) = (songs.len(), dest.to_string_lossy().into_owned());
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        if single {
            std::fs::write(&dest, interchange::render(&songs[0], format)).map_err(|e| format!("Writing {}: {e}", dest.display()))?;
            return Ok(());
        }
        let file = std::fs::File::create(&dest).map_err(|e| format!("Creating {}: {e}", dest.display()))?;
        interchange::write_zip(&songs, format, file).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(Some(Exported { path: shown, songs: count }))
}
