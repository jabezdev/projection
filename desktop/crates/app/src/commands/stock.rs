use tauri::Manager;

use protocol::model::{new_id, MediaFile, MediaKind};

use crate::settings::ConfigStore;
use crate::stock::{self, StockItem, StockKind, StockProvider, StockSearchResult};
use crate::AppState;

use super::DataDir;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockKeys {
    pexels: String,
    pixabay: String,
}

#[tauri::command]
pub fn get_stock_keys(config: tauri::State<ConfigStore>) -> StockKeys {
    let cfg = config.get();
    StockKeys { pexels: cfg.pexels_api_key, pixabay: cfg.pixabay_api_key }
}

#[tauri::command]
pub fn set_stock_keys(config: tauri::State<ConfigStore>, pexels: String, pixabay: String) -> Result<StockKeys, String> {
    let updated = config.update(|c| {
        c.pexels_api_key = pexels.trim().to_string();
        c.pixabay_api_key = pixabay.trim().to_string();
    })?;
    Ok(StockKeys { pexels: updated.pexels_api_key, pixabay: updated.pixabay_api_key })
}

#[tauri::command]
pub async fn search_stock_media(
    config: tauri::State<'_, ConfigStore>,
    provider: StockProvider,
    kind: StockKind,
    query: String,
    page: u32,
) -> Result<StockSearchResult, String> {
    let cfg = config.get();
    stock::search(provider, kind, &query, page, &cfg.pexels_api_key, &cfg.pixabay_api_key).await
}

#[tauri::command]
pub async fn import_stock_media(app: tauri::AppHandle, item: StockItem) -> Result<MediaFile, String> {
    let data_dir = app.state::<DataDir>().0.clone();
    let path = stock::download_to_library(&data_dir, &item).await?;
    let path_string = path.to_string_lossy().into_owned();
    app.asset_protocol_scope().allow_file(&path).map_err(|e| e.to_string())?;
    let kind = match item.kind {
        StockKind::Image => MediaKind::Image,
        StockKind::Video => MediaKind::Video,
    };
    let title = if item.title.trim().is_empty() { format!("Stock {}", item.id) } else { item.title.trim().to_string() };
    let db = app.state::<AppState>().db.clone();
    let db = db.lock().map_err(|e| e.to_string())?;
    if let Some(existing) = db.media_file_at(&path_string).map_err(|e| e.to_string())? {
        return Ok(existing);
    }
    let media = MediaFile {
        id: new_id(),
        title,
        kind,
        hash: None,
        path: Some(path_string),
        tags: vec!["Stock".into()],
        defaults: None,
    };
    db.save_media_file(&media).map_err(|e| e.to_string())?;
    Ok(media)
}
