use serde::Deserialize;

use super::parse::{clean_title, parse_pexels_photos, parse_pexels_videos, parse_pixabay_photos, parse_pixabay_videos, url_extension, PER_PAGE};
use super::{StockItem, StockKind, StockProvider, StockSearchResult};

pub(super) fn encode_query(base: &str, params: &[(&str, &str)]) -> String {
    let mut url = String::from(base);
    for (i, (key, value)) in params.iter().enumerate() {
        url.push(if i == 0 { '?' } else { '&' });
        push_encoded(&mut url, key);
        url.push('=');
        push_encoded(&mut url, value);
    }
    url
}

fn push_encoded(out: &mut String, text: &str) {
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => {
                use std::fmt::Write;
                let _ = write!(out, "%{byte:02X}");
            }
        }
    }
}

pub(super) async fn search_openverse(http: &reqwest::Client, query: &str, page: u32) -> Result<StockSearchResult, String> {
    let page_s = page.to_string();
    let per_page_s = PER_PAGE.to_string();
    let url = encode_query(
        "https://api.openverse.org/v1/images/",
        &[("q", query), ("page", &page_s), ("page_size", &per_page_s), ("license_type", "commercial,modification"), ("mature", "false")],
    );
    let response = http.get(url).send().await.map_err(|e| network_error("Openverse", e))?;
    let body = check_status("Openverse", response).await?;
    parse_openverse(&body, page)
}

pub(super) async fn search_pexels(http: &reqwest::Client, kind: StockKind, query: &str, page: u32, key: &str) -> Result<StockSearchResult, String> {
    let base = match kind {
        StockKind::Image => "https://api.pexels.com/v1/search",
        StockKind::Video => "https://api.pexels.com/videos/search",
    };
    let page_s = page.to_string();
    let per_page_s = PER_PAGE.to_string();
    let url = encode_query(base, &[("query", query), ("per_page", &per_page_s), ("page", &page_s)]);
    let response = http.get(url).header("Authorization", key).send().await.map_err(|e| network_error("Pexels", e))?;
    let body = check_status("Pexels", response).await?;
    match kind {
        StockKind::Image => parse_pexels_photos(&body),
        StockKind::Video => parse_pexels_videos(&body),
    }
}

pub(super) async fn search_pixabay(http: &reqwest::Client, kind: StockKind, query: &str, page: u32, key: &str) -> Result<StockSearchResult, String> {
    let base = match kind {
        StockKind::Image => "https://pixabay.com/api/",
        StockKind::Video => "https://pixabay.com/api/videos/",
    };
    let page_s = page.to_string();
    let per_page_s = PER_PAGE.to_string();
    let mut params = vec![("key", key), ("q", query), ("safesearch", "true"), ("per_page", &per_page_s), ("page", &page_s)];
    if kind == StockKind::Image {
        params.push(("image_type", "photo"));
    }
    let url = encode_query(base, &params);
    let response = http.get(url).send().await.map_err(|e| network_error("Pixabay", e))?;
    let body = check_status("Pixabay", response).await?;
    match kind {
        StockKind::Image => parse_pixabay_photos(&body, page),
        StockKind::Video => parse_pixabay_videos(&body, page),
    }
}

fn network_error(provider: &str, error: reqwest::Error) -> String {
    if error.is_timeout() {
        format!("{provider} did not respond in time. Check your internet connection and try again.")
    } else if error.is_connect() {
        format!("Could not reach {provider}. Check your internet connection and try again.")
    } else {
        format!("Searching {provider}: {error}")
    }
}

async fn check_status(provider: &str, response: reqwest::Response) -> Result<String, String> {
    let status = response.status();
    if status.as_u16() == 401 || status.as_u16() == 403 {
        return Err(format!("{provider} rejected the API key. Check your key in API keys above."));
    }
    if status.as_u16() == 429 {
        return Err(format!("{provider} asked PALTO to slow down. Wait a minute and try again."));
    }
    if !status.is_success() {
        return Err(format!("{provider} returned an error ({}). Try again in a moment.", status.as_u16()));
    }
    response.text().await.map_err(|e| format!("Reading {provider} reply: {e}"))
}

#[derive(Deserialize)]
struct OpenverseReply {
    #[serde(default)]
    page_count: u32,
    #[serde(default)]
    results: Vec<OpenverseItem>,
}

#[derive(Deserialize)]
struct OpenverseItem {
    id: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    creator: Option<String>,
    #[serde(default)]
    license: Option<String>,
    #[serde(default)]
    width: Option<u32>,
    #[serde(default)]
    height: Option<u32>,
    #[serde(default)]
    thumbnail: Option<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    filetype: Option<String>,
}

pub(super) fn parse_openverse(body: &str, page: u32) -> Result<StockSearchResult, String> {
    let reply: OpenverseReply = serde_json::from_str(body).map_err(|e| format!("Reading Openverse results: {e}"))?;
    let items = reply
        .results
        .into_iter()
        .filter_map(|item| {
            let download_url = item.url.filter(|u| u.starts_with("https://"))?;
            let thumb_url = item.thumbnail.filter(|u| u.starts_with("https://")).unwrap_or_else(|| download_url.clone());
            let author = item.creator.unwrap_or_else(|| "Unknown".into());
            let title = clean_title(item.title.as_deref(), &format!("Photo by {author}"));
            let license = item.license.map(|l| l.to_uppercase()).unwrap_or_else(|| "CC".into());
            let extension = item.filetype.unwrap_or_else(|| url_extension(&download_url, "jpg"));
            Some(StockItem {
                id: item.id,
                provider: StockProvider::Openverse,
                kind: StockKind::Image,
                title,
                author,
                license,
                width: item.width.unwrap_or(0),
                height: item.height.unwrap_or(0),
                duration_secs: None,
                thumb_url,
                download_url,
                extension,
            })
        })
        .collect();
    Ok(StockSearchResult { items, has_more: page < reply.page_count })
}
