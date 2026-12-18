use std::collections::BTreeSet;
use std::time::Duration;

use bible::{
    clear_online_cache, load_online_config, parse_api_bible_chapter, parse_esv_response, parse_helloao_chapter,
    save_online_config, store_cached_chapter, BibleInfo, Bibles, OnlineBible, OnlineSourceKind,
};
use protocol::EngineCommand;
use serde::Serialize;
use tauri::Manager;

use crate::library::bibles::BibleStore;
use crate::AppState;

const ONLINE_TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OnlineBibleSettings {
    pub has_esv_key: bool,
    pub has_api_bible_key: bool,
    pub enabled: Vec<OnlineBible>,
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(ONLINE_TIMEOUT)
        .user_agent(concat!("PALTO/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| format!("Could not start HTTP client: {e}"))
}

fn bibles_dir(bibles: &Bibles) -> Result<&std::path::Path, String> {
    bibles.dir().ok_or_else(|| "No Bible folder is configured".to_string())
}

#[tauri::command]
pub fn get_online_bible_settings(app: tauri::AppHandle) -> Result<OnlineBibleSettings, String> {
    let bibles = app.state::<BibleStore>().0.clone();
    let dir = bibles_dir(&bibles)?;
    let cfg = load_online_config(dir);
    Ok(OnlineBibleSettings {
        has_esv_key: !cfg.esv_key.trim().is_empty(),
        has_api_bible_key: !cfg.api_bible_key.trim().is_empty(),
        enabled: cfg.enabled,
    })
}

#[tauri::command]
pub fn save_online_bible_keys(
    app: tauri::AppHandle,
    esv_key: Option<String>,
    api_bible_key: Option<String>,
) -> Result<OnlineBibleSettings, String> {
    let bibles = app.state::<BibleStore>().0.clone();
    let dir = bibles_dir(&bibles)?;
    let mut cfg = load_online_config(dir);
    if let Some(key) = esv_key {
        cfg.esv_key = key.trim().to_string();
    }
    if let Some(key) = api_bible_key {
        cfg.api_bible_key = key.trim().to_string();
    }
    save_online_config(dir, &cfg).map_err(|e| format!("{e:#}"))?;
    Ok(OnlineBibleSettings {
        has_esv_key: !cfg.esv_key.trim().is_empty(),
        has_api_bible_key: !cfg.api_bible_key.trim().is_empty(),
        enabled: cfg.enabled,
    })
}

#[tauri::command]
pub async fn browse_online_bibles(app: tauri::AppHandle, source: OnlineSourceKind) -> Result<Vec<OnlineBible>, String> {
    let bibles = app.state::<BibleStore>().0.clone();
    let cfg = {
        let dir = bibles_dir(&bibles)?;
        load_online_config(dir)
    };
    match source {
        OnlineSourceKind::Esv => {
            if cfg.esv_key.trim().is_empty() {
                return Err("Add your Crossway ESV API key first".into());
            }
            Ok(vec![OnlineBible {
                id: "online:esv".into(),
                source: OnlineSourceKind::Esv,
                remote_id: "esv".into(),
                name: "English Standard Version (ESV)".into(),
                abbreviation: "ESV".into(),
                language: "en".into(),
                licensed: true,
                copyright: Some("Scripture quotations are from the ESV Bible (Crossway).".into()),
            }])
        }
        OnlineSourceKind::HelloAo => {
            let resp = client()?
                .get("https://bible.helloao.org/api/available_translations.json")
                .send()
                .await
                .map_err(|e| format!("Could not reach HelloAO Bible API: {e}"))?;
            if !resp.status().is_success() {
                return Err(format!("HelloAO API returned {}", resp.status()));
            }
            let body: serde_json::Value = resp.json().await.map_err(|e| format!("Invalid HelloAO response: {e}"))?;
            let list = body.get("translations").and_then(|v| v.as_array()).cloned().unwrap_or_default();
            Ok(list
                .into_iter()
                .filter_map(|t| {
                    let remote_id = t.get("id")?.as_str()?.to_string();
                    let name = t.get("englishName").or_else(|| t.get("name"))?.as_str()?.to_string();
                    let abbr = t.get("shortName").and_then(|v| v.as_str()).unwrap_or(&remote_id).to_string();
                    let lang = t.get("language").and_then(|v| v.as_str()).unwrap_or("en").to_lowercase();
                    let license = t.get("licenseNotes").and_then(|v| v.as_str()).map(str::to_string);
                    Some(OnlineBible {
                        id: format!("online:helloao:{}", remote_id.to_lowercase()),
                        source: OnlineSourceKind::HelloAo,
                        remote_id,
                        name,
                        abbreviation: abbr,
                        language: lang,
                        licensed: false,
                        copyright: license,
                    })
                })
                .collect())
        }
        OnlineSourceKind::ApiBible => {
            if cfg.api_bible_key.trim().is_empty() {
                return Err("Add your API.Bible key first".into());
            }
            let resp = client()?
                .get("https://api.scripture.api.bible/v1/bibles")
                .header("api-key", cfg.api_bible_key.trim())
                .send()
                .await
                .map_err(|e| format!("Could not reach API.Bible: {e}"))?;
            if !resp.status().is_success() {
                return Err(format!("API.Bible returned {} (check your API key)", resp.status()));
            }
            let body: serde_json::Value = resp.json().await.map_err(|e| format!("Invalid API.Bible response: {e}"))?;
            let list = body.get("data").and_then(|v| v.as_array()).cloned().unwrap_or_default();
            Ok(list
                .into_iter()
                .filter_map(|t| {
                    let remote_id = t.get("id")?.as_str()?.to_string();
                    let name = t.get("name")?.as_str()?.to_string();
                    let abbr = t.get("abbreviationLocal").or_else(|| t.get("abbreviation")).and_then(|v| v.as_str()).unwrap_or("BIBLE").to_string();
                    let lang = t.pointer("/language/id").and_then(|v| v.as_str()).unwrap_or("en").to_lowercase();
                    let copyright = t.get("copyright").and_then(|v| v.as_str()).map(str::to_string);
                    Some(OnlineBible {
                        id: format!("online:apibible:{}", remote_id.to_lowercase()),
                        source: OnlineSourceKind::ApiBible,
                        remote_id,
                        name,
                        abbreviation: abbr,
                        language: lang,
                        licensed: true,
                        copyright,
                    })
                })
                .collect())
        }
    }
}

#[tauri::command]
pub fn enable_online_bible(app: tauri::AppHandle, bible: OnlineBible) -> Result<BibleInfo, String> {
    let bibles = app.state::<BibleStore>().0.clone();
    let dir = bibles_dir(&bibles)?;
    let mut cfg = load_online_config(dir);
    cfg.enabled.retain(|b| b.id != bible.id);
    let info = bible.to_bible_info();
    cfg.enabled.push(bible);
    save_online_config(dir, &cfg).map_err(|e| format!("{e:#}"))?;
    bibles.invalidate(Some(&info.id));
    app.state::<AppState>().send(EngineCommand::RefreshService)?;
    Ok(info)
}

#[tauri::command]
pub fn disable_online_bible(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let bibles = app.state::<BibleStore>().0.clone();
    let dir = bibles_dir(&bibles)?;
    let mut cfg = load_online_config(dir);
    cfg.enabled.retain(|b| b.id != id);
    save_online_config(dir, &cfg).map_err(|e| format!("{e:#}"))?;
    bibles.invalidate(Some(&id));
    app.state::<AppState>().send(EngineCommand::RefreshService)
}

#[tauri::command]
pub fn clear_online_bible_cache(app: tauri::AppHandle) -> Result<usize, String> {
    let bibles = app.state::<BibleStore>().0.clone();
    let dir = bibles_dir(&bibles)?;
    let count = clear_online_cache(dir).map_err(|e| format!("{e:#}"))?;
    bibles.invalidate(None);
    app.state::<AppState>().send(EngineCommand::RefreshService)?;
    Ok(count)
}

#[tauri::command]
pub fn update_bible_license(
    app: tauri::AppHandle,
    id: String,
    license: Option<String>,
    copyright: Option<String>,
    publisher: Option<String>,
    licensed: bool,
) -> Result<BibleInfo, String> {
    let info = app
        .state::<BibleStore>()
        .0
        .update_license(&id, license, copyright, publisher, licensed)
        .map_err(|e| format!("{e:#}"))?;
    app.state::<AppState>().send(EngineCommand::RefreshService)?;
    Ok(info)
}

pub async fn ensure_online_chapters(bibles: &Bibles, reference: &str, translation_id: &str) -> Result<(), String> {
    let Some(online) = bibles.find_online(translation_id) else { return Ok(()) };
    let Ok(spans) = bible::parse_reference(reference) else { return Ok(()) };
    let dir = bibles_dir(bibles)?.to_path_buf();
    let cached = bibles.get(translation_id);
    let mut needed = BTreeSet::new();
    for span in spans {
        for ch in span.from.0..=span.to.0 {
            let present = cached.as_ref().is_some_and(|b| !b.chapter(span.book, ch).is_empty());
            if !present {
                needed.insert((span.book, ch));
            }
        }
    }
    if needed.is_empty() {
        return Ok(());
    }
    let cfg = load_online_config(&dir);
    let http = client()?;
    let now = crate::now_ms();
    for (book_idx, chapter) in needed.into_iter().take(6) {
        let Some(book_info) = bible::book(book_idx) else { continue };
        let verses = match online.source {
            OnlineSourceKind::HelloAo => {
                let url = format!("https://bible.helloao.org/api/{}/{}/{}.json", online.remote_id, book_info.code, chapter);
                let resp = http.get(&url).send().await.map_err(|e| format!("HelloAO fetch failed: {e}"))?;
                if !resp.status().is_success() {
                    return Err(format!("HelloAO returned {}", resp.status()));
                }
                let text = resp.text().await.map_err(|e| e.to_string())?;
                parse_helloao_chapter(book_idx, chapter, &text).map_err(|e| format!("{e:#}"))?
            }
            OnlineSourceKind::Esv => {
                if cfg.esv_key.trim().is_empty() {
                    return Err("ESV API key is not configured".into());
                }
                let q = format!("{} {}", book_info.en, chapter).replace(' ', "+");
                let url = format!(
                    "https://api.esv.org/v3/passage/text/?q={q}&include-headings=false&include-footnotes=false&include-verse-numbers=true&include-short-copyright=false&include-passage-references=false"
                );
                let resp = http
                    .get(&url)
                    .header("Authorization", format!("Token {}", cfg.esv_key.trim()))
                    .send()
                    .await
                    .map_err(|e| format!("ESV API fetch failed: {e}"))?;
                if !resp.status().is_success() {
                    return Err(format!("ESV API returned {}", resp.status()));
                }
                let text = resp.text().await.map_err(|e| e.to_string())?;
                parse_esv_response(book_idx, chapter, &text).map_err(|e| format!("{e:#}"))?
            }
            OnlineSourceKind::ApiBible => {
                if cfg.api_bible_key.trim().is_empty() {
                    return Err("API.Bible key is not configured".into());
                }
                let chapter_id = format!("{}.{}", book_info.code, chapter);
                let url = format!(
                    "https://api.scripture.api.bible/v1/bibles/{}/chapters/{}?content-type=text&include-notes=false&include-titles=false&include-verse-numbers=true",
                    online.remote_id, chapter_id
                );
                let resp = http
                    .get(&url)
                    .header("api-key", cfg.api_bible_key.trim())
                    .send()
                    .await
                    .map_err(|e| format!("API.Bible fetch failed: {e}"))?;
                if !resp.status().is_success() {
                    return Err(format!("API.Bible returned {}", resp.status()));
                }
                let text = resp.text().await.map_err(|e| e.to_string())?;
                parse_api_bible_chapter(book_idx, chapter, &text).map_err(|e| format!("{e:#}"))?
            }
        };
        if !verses.is_empty() {
            store_cached_chapter(&dir, translation_id, book_idx, chapter, &verses, now).map_err(|e| format!("{e:#}"))?;
        }
    }
    bibles.invalidate(Some(translation_id));
    Ok(())
}
