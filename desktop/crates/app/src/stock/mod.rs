mod parse;
mod providers;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};

const MAX_STOCK_BYTES: u64 = 200 * 1024 * 1024;
const USER_AGENT: &str = concat!("PALTO/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StockProvider {
    Openverse,
    Pexels,
    Pixabay,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StockKind {
    Image,
    Video,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StockItem {
    pub id: String,
    pub provider: StockProvider,
    pub kind: StockKind,
    pub title: String,
    pub author: String,
    pub license: String,
    pub width: u32,
    pub height: u32,
    pub duration_secs: Option<u32>,
    pub thumb_url: String,
    pub download_url: String,
    pub extension: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StockSearchResult {
    pub items: Vec<StockItem>,
    pub has_more: bool,
}

fn client(timeout: Duration) -> Result<reqwest::Client, String> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(Duration::from_secs(10))
        .timeout(timeout)
        .build()
        .map_err(|e| format!("Starting network client: {e}"))
}

pub async fn search(
    provider: StockProvider,
    kind: StockKind,
    query: &str,
    page: u32,
    pexels_key: &str,
    pixabay_key: &str,
) -> Result<StockSearchResult, String> {
    let query = query.trim();
    if query.is_empty() {
        return Err("Type a topic to search, like sky or worship.".into());
    }
    let page = page.max(1);
    let http = client(Duration::from_secs(20))?;
    match provider {
        StockProvider::Openverse => {
            if kind == StockKind::Video {
                return Err("Openverse provides free photos only. Choose Pexels or Pixabay for videos.".into());
            }
            providers::search_openverse(&http, query, page).await
        }
        StockProvider::Pexels => {
            let key = pexels_key.trim();
            if key.is_empty() {
                return Err("Add your free Pexels API key in API keys above to search Pexels.".into());
            }
            providers::search_pexels(&http, kind, query, page, key).await
        }
        StockProvider::Pixabay => {
            let key = pixabay_key.trim();
            if key.is_empty() {
                return Err("Add your free Pixabay API key in API keys above to search Pixabay.".into());
            }
            providers::search_pixabay(&http, kind, query, page, key).await
        }
    }
}

pub fn valid_https_url(url: &str) -> Result<&str, String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") || trimmed.len() <= "https://".len() {
        return Err("Only HTTPS download links are allowed.".into());
    }
    Ok(trimmed)
}

pub fn safe_extension(ext: &str, kind: StockKind) -> &'static str {
    match (kind, ext.trim().trim_start_matches('.').to_ascii_lowercase().as_str()) {
        (StockKind::Image, "png") => "png",
        (StockKind::Image, "webp") => "webp",
        (StockKind::Image, _) => "jpg",
        (StockKind::Video, "webm") => "webm",
        (StockKind::Video, _) => "mp4",
    }
}

pub fn safe_stem(title: &str, fallback_id: &str) -> String {
    let cleaned: String = title
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || " _-".contains(c) { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let trimmed: String = cleaned.chars().take(60).collect();
    if trimmed.is_empty() { format!("stock-{fallback_id}") } else { trimmed }
}

pub async fn download_to_library(data_dir: &Path, item: &StockItem) -> Result<PathBuf, String> {
    let url = valid_https_url(&item.download_url)?;
    let http = client(Duration::from_secs(120))?;
    let response = http.get(url).send().await.map_err(|e| format!("Downloading stock file: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("The stock service returned {} when downloading this file.", response.status().as_u16()));
    }
    if response.content_length().is_some_and(|len| len > MAX_STOCK_BYTES) {
        return Err("This stock file is over 200 MB. Pick a smaller file.".into());
    }
    let folder = data_dir.join(crate::library::MEDIA_FOLDER);
    std::fs::create_dir_all(&folder).map_err(|e| format!("Preparing media folder: {e}"))?;
    let stem = safe_stem(&item.title, &item.id);
    let ext = safe_extension(&item.extension, item.kind);
    let temp = folder.join(format!("{}.{ext}.partial", uuid::Uuid::new_v4()));
    let mut file = std::fs::File::create(&temp).map_err(|e| format!("Creating download file: {e}"))?;
    let mut stream = response.bytes_stream();
    let mut written = 0u64;
    let download: Result<(), String> = async {
        use std::io::Write;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| format!("Downloading stock file: {e}"))?;
            written += chunk.len() as u64;
            if written > MAX_STOCK_BYTES {
                return Err("This stock file is over 200 MB. Pick a smaller file.".into());
            }
            file.write_all(&chunk).map_err(|e| format!("Saving stock file: {e}"))?;
        }
        if written == 0 {
            return Err("The downloaded file was empty.".into());
        }
        Ok(())
    }
    .await;
    drop(file);
    if let Err(error) = download {
        let _ = std::fs::remove_file(&temp);
        return Err(error);
    }
    let final_path = unique_media_path(&folder, &stem, ext);
    if let Err(e) = std::fs::rename(&temp, &final_path) {
        let _ = std::fs::remove_file(&temp);
        return Err(format!("Saving stock file: {e}"));
    }
    Ok(final_path)
}

fn unique_media_path(folder: &Path, stem: &str, ext: &str) -> PathBuf {
    for attempt in 1.. {
        let name = if attempt == 1 { format!("{stem}.{ext}") } else { format!("{stem} ({attempt}).{ext}") };
        let candidate = folder.join(name);
        if !candidate.exists() {
            return candidate;
        }
    }
    unreachable!("the loop returns")
}
