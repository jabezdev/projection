use tauri_plugin_dialog::DialogExt;

use crate::library::slideshow::{ordered_images, Order, SLIDESHOW_LIMIT};

use super::*;

#[derive(serde::Serialize)]
pub struct FolderImages {
    folder: String,
    paths: Vec<String>,
    truncated: bool,
}

#[tauri::command]
pub async fn choose_presentation_folder(app: tauri::AppHandle, order: Order) -> Result<Option<FolderImages>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog().file().set_title("Choose a folder of pictures").pick_folder(move |folder| {
        let _ = sender.send(folder);
    });
    let Some(folder) = receiver.await.map_err(|e| e.to_string())? else { return Ok(None) };
    let folder = folder.into_path().map_err(|e| e.to_string())?;
    let found = {
        let folder = folder.clone();
        tauri::async_runtime::spawn_blocking(move || ordered_images(&folder, order, |p| media_kind_of(p) == Some(protocol::model::MediaKind::Image)))
            .await
            .map_err(|e| e.to_string())?
    };
    if found.is_empty() {
        return Err("That folder has no pictures in it. Choose a folder with PNG, JPG, WebP, GIF or BMP files.".into());
    }
    let mut paths = Vec::with_capacity(found.len());
    for file in &found {
        paths.push(import_into_library(&app, file.clone()).await?);
    }
    let name = folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(Some(FolderImages { folder: name, truncated: found.len() >= SLIDESHOW_LIMIT, paths }))
}
