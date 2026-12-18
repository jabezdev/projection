use serde::Deserialize;

use super::{StockItem, StockKind, StockProvider, StockSearchResult};

pub(super) const PER_PAGE: u32 = 24;
const MAX_VIDEO_WIDTH: u32 = 1920;

#[derive(Deserialize)]
struct PexelsPhotoReply {
    #[serde(default)]
    next_page: Option<String>,
    #[serde(default)]
    photos: Vec<PexelsPhoto>,
}

#[derive(Deserialize)]
struct PexelsPhoto {
    id: u64,
    #[serde(default)]
    width: u32,
    #[serde(default)]
    height: u32,
    #[serde(default)]
    photographer: String,
    #[serde(default)]
    alt: String,
    src: PexelsPhotoSrc,
}

#[derive(Deserialize)]
struct PexelsPhotoSrc {
    #[serde(default)]
    medium: String,
    #[serde(default)]
    large2x: String,
    #[serde(default)]
    large: String,
    #[serde(default)]
    original: String,
}

pub(super) fn parse_pexels_photos(body: &str) -> Result<StockSearchResult, String> {
    let reply: PexelsPhotoReply = serde_json::from_str(body).map_err(|e| format!("Reading Pexels results: {e}"))?;
    let items = reply
        .photos
        .into_iter()
        .filter_map(|p| {
            let download_url = [p.src.large2x, p.src.large, p.src.original].into_iter().find(|u| u.starts_with("https://"))?;
            let thumb_url = if p.src.medium.starts_with("https://") { p.src.medium } else { download_url.clone() };
            let author = if p.photographer.trim().is_empty() { "Pexels".into() } else { p.photographer };
            let title = clean_title(Some(&p.alt), &format!("Photo by {author}"));
            Some(StockItem {
                id: p.id.to_string(),
                provider: StockProvider::Pexels,
                kind: StockKind::Image,
                title,
                author,
                license: "Pexels License".into(),
                width: p.width,
                height: p.height,
                duration_secs: None,
                thumb_url,
                download_url,
                extension: "jpg".into(),
            })
        })
        .collect();
    Ok(StockSearchResult { items, has_more: reply.next_page.is_some() })
}

#[derive(Deserialize)]
struct PexelsVideoReply {
    #[serde(default)]
    next_page: Option<String>,
    #[serde(default)]
    videos: Vec<PexelsVideo>,
}

#[derive(Deserialize)]
struct PexelsVideo {
    id: u64,
    #[serde(default)]
    duration: u32,
    #[serde(default)]
    image: String,
    #[serde(default)]
    user: PexelsUser,
    #[serde(default)]
    video_files: Vec<PexelsVideoFile>,
}

#[derive(Deserialize, Default)]
struct PexelsUser {
    #[serde(default)]
    name: String,
}

#[derive(Deserialize)]
struct PexelsVideoFile {
    #[serde(default)]
    file_type: String,
    #[serde(default)]
    width: Option<u32>,
    #[serde(default)]
    height: Option<u32>,
    #[serde(default)]
    link: String,
}

pub(super) fn parse_pexels_videos(body: &str) -> Result<StockSearchResult, String> {
    let reply: PexelsVideoReply = serde_json::from_str(body).map_err(|e| format!("Reading Pexels videos: {e}"))?;
    let items = reply
        .videos
        .into_iter()
        .filter_map(|v| {
            let mp4s: Vec<&PexelsVideoFile> = v
                .video_files
                .iter()
                .filter(|f| f.file_type.eq_ignore_ascii_case("video/mp4") && f.link.starts_with("https://"))
                .collect();
            let chosen = mp4s
                .iter()
                .filter(|f| f.width.unwrap_or(0) <= MAX_VIDEO_WIDTH)
                .max_by_key(|f| f.width.unwrap_or(0))
                .or_else(|| mp4s.iter().min_by_key(|f| f.width.unwrap_or(u32::MAX)))?;
            let author = if v.user.name.trim().is_empty() { "Pexels".into() } else { v.user.name };
            Some(StockItem {
                id: v.id.to_string(),
                provider: StockProvider::Pexels,
                kind: StockKind::Video,
                title: format!("Video by {author}"),
                author,
                license: "Pexels License".into(),
                width: chosen.width.unwrap_or(0),
                height: chosen.height.unwrap_or(0),
                duration_secs: Some(v.duration),
                thumb_url: v.image,
                download_url: chosen.link.clone(),
                extension: "mp4".into(),
            })
        })
        .collect();
    Ok(StockSearchResult { items, has_more: reply.next_page.is_some() })
}

#[derive(Deserialize)]
struct PixabayPhotoReply {
    #[serde(default, rename = "totalHits")]
    total_hits: u32,
    #[serde(default)]
    hits: Vec<PixabayPhoto>,
}

#[derive(Deserialize)]
struct PixabayPhoto {
    id: u64,
    #[serde(default)]
    tags: String,
    #[serde(default)]
    user: String,
    #[serde(default, rename = "imageWidth")]
    image_width: u32,
    #[serde(default, rename = "imageHeight")]
    image_height: u32,
    #[serde(default, rename = "webformatURL")]
    webformat_url: String,
    #[serde(default, rename = "largeImageURL")]
    large_image_url: String,
}

pub(super) fn parse_pixabay_photos(body: &str, page: u32) -> Result<StockSearchResult, String> {
    let reply: PixabayPhotoReply = serde_json::from_str(body).map_err(|e| format!("Reading Pixabay results: {e}"))?;
    let items = reply
        .hits
        .into_iter()
        .filter_map(|p| {
            let download_url = if p.large_image_url.starts_with("https://") { p.large_image_url } else { return None };
            let thumb_url = if p.webformat_url.starts_with("https://") { p.webformat_url } else { download_url.clone() };
            let author = if p.user.trim().is_empty() { "Pixabay".into() } else { p.user };
            let title = clean_title(Some(&p.tags), &format!("Photo by {author}"));
            let extension = url_extension(&download_url, "jpg");
            Some(StockItem {
                id: p.id.to_string(),
                provider: StockProvider::Pixabay,
                kind: StockKind::Image,
                title,
                author,
                license: "Pixabay License".into(),
                width: p.image_width,
                height: p.image_height,
                duration_secs: None,
                thumb_url,
                download_url,
                extension,
            })
        })
        .collect();
    Ok(StockSearchResult { items, has_more: page * PER_PAGE < reply.total_hits })
}

#[derive(Deserialize)]
struct PixabayVideoReply {
    #[serde(default, rename = "totalHits")]
    total_hits: u32,
    #[serde(default)]
    hits: Vec<PixabayVideo>,
}

#[derive(Deserialize)]
struct PixabayVideo {
    id: u64,
    #[serde(default)]
    tags: String,
    #[serde(default)]
    user: String,
    #[serde(default)]
    duration: u32,
    #[serde(default)]
    videos: PixabayVideoVariants,
}

#[derive(Deserialize, Default)]
struct PixabayVideoVariants {
    #[serde(default)]
    large: Option<PixabayVideoFile>,
    #[serde(default)]
    medium: Option<PixabayVideoFile>,
    #[serde(default)]
    small: Option<PixabayVideoFile>,
}

#[derive(Deserialize)]
struct PixabayVideoFile {
    #[serde(default)]
    url: String,
    #[serde(default)]
    width: u32,
    #[serde(default)]
    height: u32,
    #[serde(default)]
    thumbnail: String,
}

pub(super) fn parse_pixabay_videos(body: &str, page: u32) -> Result<StockSearchResult, String> {
    let reply: PixabayVideoReply = serde_json::from_str(body).map_err(|e| format!("Reading Pixabay videos: {e}"))?;
    let items = reply
        .hits
        .into_iter()
        .filter_map(|v| {
            let candidates: Vec<&PixabayVideoFile> = [v.videos.large.as_ref(), v.videos.medium.as_ref(), v.videos.small.as_ref()]
                .into_iter()
                .flatten()
                .filter(|f| f.url.starts_with("https://"))
                .collect();
            let chosen = candidates
                .iter()
                .filter(|f| f.width <= MAX_VIDEO_WIDTH)
                .max_by_key(|f| f.width)
                .or_else(|| candidates.iter().min_by_key(|f| f.width))?;
            let author = if v.user.trim().is_empty() { "Pixabay".into() } else { v.user };
            let title = clean_title(Some(&v.tags), &format!("Video by {author}"));
            Some(StockItem {
                id: v.id.to_string(),
                provider: StockProvider::Pixabay,
                kind: StockKind::Video,
                title,
                author,
                license: "Pixabay License".into(),
                width: chosen.width,
                height: chosen.height,
                duration_secs: Some(v.duration),
                thumb_url: chosen.thumbnail.clone(),
                download_url: chosen.url.clone(),
                extension: "mp4".into(),
            })
        })
        .collect();
    Ok(StockSearchResult { items, has_more: page * PER_PAGE < reply.total_hits })
}

pub(super) fn clean_title(raw: Option<&str>, fallback: &str) -> String {
    let trimmed = raw.unwrap_or("").trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.chars().take(80).collect()
    }
}

pub(super) fn url_extension(url: &str, fallback: &str) -> String {
    let path = url.split('?').next().unwrap_or(url);
    path.rsplit('.').next().filter(|e| e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric())).unwrap_or(fallback).to_ascii_lowercase()
}
