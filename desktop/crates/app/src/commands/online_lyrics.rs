use crate::library::online_lyrics::{self, OnlineSong};

#[tauri::command]
pub async fn search_online_lyrics(query: String) -> Result<Vec<OnlineSong>, String> {
    online_lyrics::search(&query).await.map_err(|e| e.to_string())
}
