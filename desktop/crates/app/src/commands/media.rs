use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

use protocol::model::{new_id, MediaFile, MediaKind};

use crate::AppState;

use super::*;

#[tauri::command]
pub fn resolve_media_path(app: tauri::AppHandle, path: String) -> Result<String, String> {
    let file = std::fs::canonicalize(&path).map_err(|e| format!("Cannot open media: {e}"))?;
    if !file.is_file() { return Err("Media must be a file".into()); }
    app.asset_protocol_scope().allow_file(&file).map_err(|e| e.to_string())?;
    Ok(file.to_string_lossy().into_owned())
}

fn cached_preview(app: &tauri::AppHandle, path: String, folder: &str, extension: &str, make: impl FnOnce(&std::path::Path, &std::path::Path) -> Result<(), String>) -> Result<String, String> {
    use std::hash::{Hash, Hasher};
    let file = std::fs::canonicalize(path).map_err(|e| e.to_string())?;
    let metadata = file.metadata().map_err(|e| e.to_string())?;
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    file.hash(&mut hash); metadata.len().hash(&mut hash); metadata.modified().ok().hash(&mut hash);
    let cache = app.path().app_cache_dir().map_err(|e| e.to_string())?.join(folder);
    std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
    let preview = cache.join(format!("{:x}.{extension}", hash.finish()));
    if !preview.exists() {
        let temporary = cache.join(format!("{}.{extension}", uuid::Uuid::new_v4()));
        make(&file, &temporary)?;
        std::fs::rename(&temporary, &preview).map_err(|e| e.to_string())?;
    }
    app.asset_protocol_scope().allow_file(&preview).map_err(|e| e.to_string())?;
    Ok(preview.to_string_lossy().into_owned())
}

#[tauri::command]
pub async fn video_thumbnail(app: tauri::AppHandle, path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || cached_preview(&app, path, "video-thumbnails", "jpg", |file, out| {
        let frame = media_engine::poster(&file.to_string_lossy(), 640).map_err(|e| format!("Thumbnail: {e:#}"))?;
        image::save_buffer_with_format(out, &frame.rgb, frame.width, frame.height, image::ColorType::Rgb8, image::ImageFormat::Jpeg).map_err(|e| e.to_string())
    })).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn image_thumbnail(app: tauri::AppHandle, path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || cached_preview(&app, path, "image-thumbnails", "png", |file, out| {
        let source = image::open(file).map_err(|e| format!("Thumbnail: {e}"))?;
        source.thumbnail(320, 320).save_with_format(out, image::ImageFormat::Png).map_err(|e| e.to_string())
    })).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn choose_presentation_images(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog().file().set_title("Choose presentation images").add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"]).pick_files(move |files| { let _ = sender.send(files); });
    let files = receiver.await.map_err(|e| e.to_string())?.unwrap_or_default();
    let paths = files.into_iter().map(|file| file.into_path().map_err(|e| e.to_string())).collect::<Result<Vec<_>, _>>()?;
    let mut imported = Vec::with_capacity(paths.len());
    for path in paths {
        imported.push(import_into_library(&app, path).await?);
    }
    Ok(imported)
}

pub(super) async fn import_into_library(app: &tauri::AppHandle, path: std::path::PathBuf) -> Result<String, String> {
    let data_dir = app.state::<DataDir>().0.clone();
    let copy = tauri::async_runtime::spawn_blocking(move || crate::library::import_file(&data_dir, &path).map_err(|e| format!("Copying {} into the library: {e}", path.display())))
        .await.map_err(|e| e.to_string())??;
    app.asset_protocol_scope().allow_file(&copy).map_err(|e| e.to_string())?;
    Ok(copy.to_string_lossy().into_owned())
}

#[tauri::command]
pub async fn choose_media_file(app: tauri::AppHandle, kind: String) -> Result<Option<String>, String> {
    let extensions: &[&str] = match kind.as_str() {
        "image" => &["png", "jpg", "jpeg", "webp", "gif", "bmp"],
        "audio" => &["mp3", "wav", "ogg", "flac", "m4a", "aac"],
        "video" => &["mp4", "mov", "mkv", "webm", "avi"],
        "logo" => &["png", "jpg", "jpeg", "webp", "gif", "bmp", "mp4", "m4v", "mov", "mkv", "webm", "avi"],
        _ => &["png", "jpg", "jpeg", "webp", "mp4", "mov", "mkv", "webm"],
    };
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog().file().set_title("Choose media").add_filter("Media files", extensions).pick_file(move |file| { let _ = sender.send(file); });
    let Some(file) = receiver.await.map_err(|e| e.to_string())? else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    if kind == "logo" {
        return import_into_library(&app, path).await.map(Some);
    }
    Ok(Some(path.to_string_lossy().into_owned()))
}

#[tauri::command]
pub fn list_media(state: tauri::State<AppState>, app: tauri::AppHandle) -> Result<Vec<MediaFile>, String> {
    let media = state.db.lock().map_err(|e| e.to_string())?.list_media_files().map_err(|e| e.to_string())?;
    for path in media.iter().filter_map(|m| m.path.as_ref()) { app.asset_protocol_scope().allow_file(path).map_err(|e| e.to_string())?; }
    Ok(media)
}

#[tauri::command]
pub async fn create_media(app: tauri::AppHandle, title: String, kind: MediaKind, path: String) -> Result<MediaFile, String> {
    let file = std::fs::canonicalize(path.trim()).map_err(|e| format!("Cannot open media file: {e}"))?;
    if !file.is_file() { return Err("Choose a media file, not a directory.".into()); }
    if title.trim().is_empty() { return Err("Enter a media title.".into()); }
    let copy = import_into_library(&app, file).await?;
    add_media(&app, title.trim().into(), kind, copy)
}

pub(super) fn add_media(app: &tauri::AppHandle, title: String, kind: MediaKind, path: String) -> Result<MediaFile, String> {
    let db = app.state::<AppState>().db.clone();
    let db = db.lock().map_err(|e| e.to_string())?;
    if let Some(existing) = db.media_file_at(&path).map_err(|e| e.to_string())? {
        return Ok(existing);
    }
    let media = MediaFile { id: new_id(), title, kind, hash: None, path: Some(path), tags: Vec::new(), defaults: None };
    db.save_media_file(&media).map_err(|e| e.to_string())?;
    Ok(media)
}

#[tauri::command]
pub fn delete_media(state: tauri::State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    if media_in_use(&db, &id).map_err(|e| e.to_string())? {
        return Err("This file is used by a service or song. Remove those references before deleting it from the library.".into());
    }
    db.delete_media_file(&id).map_err(|e| e.to_string())?;
    Ok(())
}

fn version_uses_media(version: &protocol::model::SongVersion, id: &str) -> bool {
    version.background.as_deref() == Some(id)
        || version.audio.as_ref().is_some_and(|a| a.media_id == id)
        || version.sections.iter().any(|s| s.background.as_deref() == Some(id))
}

fn media_in_use(db: &persistence::Repository, id: &str) -> anyhow::Result<bool> {
    use protocol::model::ItemContent;
    let path = db.media_file(id)?.and_then(|m| m.path);
    if db.list_library(true)?.iter().any(|song| version_uses_media(&song.current, id)) { return Ok(true); }
    for service in db.list_services()? {
        for item in service.items {
            if item.background.as_deref() == Some(id) { return Ok(true); }
            match item.content {
                ItemContent::Media { media_id, .. } if media_id == id => return Ok(true),
                ItemContent::Presentation { media_id, slides, .. } if media_id.as_deref() == Some(id) || path.as_ref().is_some_and(|path| slides.contains(path)) => return Ok(true),
                ItemContent::Song(song) => {
                    if song.arrangement.as_ref().is_some_and(|entries| entries.iter().any(|e| e.variation.background.as_deref() == Some(id))) { return Ok(true); }
                    if let Some(version_id) = song.version_id {
                        if db.song_version(&version_id)?.is_some_and(|v| version_uses_media(&v, id)) { return Ok(true); }
                    }
                }
                _ => {}
            }
        }
    }
    Ok(false)
}

#[tauri::command]
pub fn rename_media(state: tauri::State<AppState>, id: String, title: String) -> Result<(), String> {
    let title = title.trim();
    if title.is_empty() { return Err("Enter a title.".into()); }
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let mut media = db.media_file(&id).map_err(|e| e.to_string())?.ok_or_else(|| format!("Media {id} not found"))?;
    media.title = title.into();
    db.save_media_file(&media).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_media(state: tauri::State<AppState>, id: String, title: String, tags: Vec<String>, defaults: Option<protocol::VideoOptions>) -> Result<MediaFile, String> {
    let title = title.trim();
    if title.is_empty() { return Err("Enter a title.".into()); }
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let mut media = db.media_file(&id).map_err(|e| e.to_string())?.ok_or_else(|| format!("Media {id} not found"))?;
    media.title = title.into();
    media.tags = clean_tags(tags);
    media.defaults = defaults;
    db.save_media_file(&media).map_err(|e| e.to_string())?;
    Ok(media)
}

fn clean_tags(tags: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for tag in tags.into_iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) {
        if !out.iter().any(|t| t.eq_ignore_ascii_case(&tag)) { out.push(tag); }
    }
    out
}

pub fn media_kind_of(path: &std::path::Path) -> Option<MediaKind> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" => Some(MediaKind::Image),
        "mp4" | "m4v" | "mov" | "mkv" | "webm" | "avi" => Some(MediaKind::Video),
        "mp3" | "wav" | "ogg" | "flac" | "m4a" | "aac" => Some(MediaKind::Audio),
        _ => None,
    }
}

#[cfg(test)]
mod usage_tests {
    use super::*;
    use protocol::model::{ItemContent, Service, ServiceItem, Song, SongItem, SongVersion};

    fn item(content: ItemContent) -> ServiceItem {
        ServiceItem { id: new_id(), title: None, notes: None, background: None, content }
    }

    fn service(items: Vec<ServiceItem>) -> Service {
        Service { id: new_id(), scheduled_at_ms: 1, title: "Sunday".into(), leader: None, notes: None, ended_at_ms: None, items }
    }

    #[test]
    fn referenced_media_stays_protected_until_the_service_reference_is_removed() {
        let db = persistence::Repository::new(":memory:").unwrap();
        let media = MediaFile { id: "m".into(), title: "Video".into(), kind: MediaKind::Video, hash: None, path: Some("clip.mp4".into()), tags: Vec::new(), defaults: None };
        db.save_media_file(&media).unwrap();
        assert!(!media_in_use(&db, "m").unwrap());
        let mut service = service(vec![item(ItemContent::Media { media_id: "m".into(), options: Default::default() })]);
        db.save_service(&service, 1).unwrap();
        assert!(media_in_use(&db, "m").unwrap());
        service.items.clear();
        db.save_service(&service, 2).unwrap();
        assert!(!media_in_use(&db, "m").unwrap());
    }

    #[test]
    fn pinned_song_backgrounds_are_protected_even_after_the_library_background_changes() {
        let db = persistence::Repository::new(":memory:").unwrap();
        let song = Song { id: "song".into(), title: "Song".into(), current: SongVersion { id: "v1".into(), number: 1, background: Some("m".into()), ..Default::default() }, ..Default::default() };
        db.insert_song(&song, 1).unwrap();
        assert!(media_in_use(&db, "m").unwrap());
        let service = service(vec![item(ItemContent::Song(SongItem { song_id: song.id.clone(), ..Default::default() }))]);
        db.save_service(&service, 1).unwrap();
        db.end_service(&service.id, 2).unwrap();
        db.edit_song_content(&song.id, SongVersion { background: None, ..song.current.clone() }, 3).unwrap();
        assert!(media_in_use(&db, "m").unwrap(), "past services still need the earlier song background");
        db.delete_service(&service.id).unwrap();
        assert!(!media_in_use(&db, "m").unwrap());
    }
}

#[tauri::command]
pub async fn import_media_files(app: tauri::AppHandle) -> Result<Vec<MediaFile>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog().file().set_title("Import media")
        .add_filter("Images, videos and audio", &["png", "jpg", "jpeg", "webp", "gif", "bmp", "mp4", "m4v", "mov", "mkv", "webm", "avi", "mp3", "wav", "ogg", "flac", "m4a", "aac"])
        .pick_files(move |files| { let _ = sender.send(files); });
    let Some(files) = receiver.await.map_err(|e| e.to_string())? else { return Ok(Vec::new()) };
    let mut imported = Vec::new();
    for file in files {
        let path = file.into_path().map_err(|e| e.to_string())?;
        let Some(kind) = media_kind_of(&path) else { continue };
        let title = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Untitled".into());
        let copy = import_into_library(&app, path).await?;
        app.asset_protocol_scope().allow_file(&copy).map_err(|e| e.to_string())?;
        imported.push(add_media(&app, title, kind, copy)?);
    }
    Ok(imported)
}
