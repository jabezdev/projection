use std::sync::Arc;

use bible::{BibleInfo, Bibles, SearchHit, SearchResults, SearchScope};
use protocol::EngineCommand;
use serde::Serialize;
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

use crate::AppState;

pub const BIBLE_FOLDER: &str = "bibles";
const SEARCH_LIMIT: usize = 200;

pub struct BibleStore(pub Arc<Bibles>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PassageSlide {
    text: String,
    parallel: String,
    caption: String,
    book: u8,
    chapter: u16,
    verse: u16,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    red_letter: Vec<(usize, usize)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    parallel_red_letter: Vec<(usize, usize)>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PassageView {
    title: String,
    warning: Option<String>,
    slides: Vec<PassageSlide>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookOutline {
    name: String,
    short: String,
    verses: Vec<u16>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BibleLookup {
    Reference { interpreted: String, passage: PassageView },
    Search { results: SearchResults },
}

fn store(app: &tauri::AppHandle) -> Arc<Bibles> {
    app.state::<BibleStore>().0.clone()
}

#[tauri::command]
pub fn list_bibles(app: tauri::AppHandle) -> Vec<BibleInfo> {
    store(&app).list()
}

#[tauri::command]
pub async fn bible_passage(app: tauri::AppHandle, reference: String, translation: String, parallel: Option<String>) -> Result<PassageView, String> {
    let bibles = store(&app);
    let mut online_warning = None;
    if let Err(err) = crate::library::bible_online::ensure_online_chapters(&bibles, &reference, &translation).await {
        online_warning = Some(err);
    }
    if let Some(ref p) = parallel {
        let _ = crate::library::bible_online::ensure_online_chapters(&bibles, &reference, p).await;
    }
    tauri::async_runtime::spawn_blocking(move || {
        let found = bible::passage(&bibles, &reference, &translation, parallel.as_deref());
        let warning = match (found.warning, online_warning) {
            (Some(a), Some(b)) => Some(format!("{a}. {b}")),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };
        PassageView {
            title: found.title,
            warning,
            slides: found
                .slides
                .into_iter()
                .map(|s| PassageSlide {
                    text: s.text,
                    parallel: s.parallel,
                    caption: s.caption,
                    book: s.book,
                    chapter: s.chapter,
                    verse: s.verse,
                    red_letter: s.red_letter,
                    parallel_red_letter: s.parallel_red_letter,
                })
                .collect(),
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn search_bible(
    app: tauri::AppHandle,
    query: String,
    translation: Option<String>,
    scope: Option<SearchScope>,
) -> Result<SearchResults, String> {
    let bibles = store(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let scope = scope.unwrap_or_default();
        if let Some(ref id) = translation {
            if !id.is_empty() && id != "all" && bibles.get(id).is_none() {
                return Err(format!("{} is not on this computer", id.to_uppercase()));
            }
        }
        Ok(bible::search_bibles(&bibles, &query, translation.as_deref(), scope, SEARCH_LIMIT))
    })
    .await
    .map_err(|e| e.to_string())?
}

fn should_try_reference(query: &str) -> bool {
    let q = query.trim();
    if q.is_empty() || !q.chars().any(|c| c.is_ascii_digit()) {
        return false;
    }
    if q.contains('"') || q.contains('“') || q.contains('|') || q.contains(" OR ") {
        return false;
    }
    if q.split_whitespace().any(|w| w.starts_with('-') && w.len() > 1) {
        return false;
    }
    true
}

#[tauri::command]
pub async fn lookup_bible(
    app: tauri::AppHandle,
    query: String,
    translation: String,
    scope: Option<SearchScope>,
    all_translations: Option<bool>,
) -> Result<BibleLookup, String> {
    let bibles = store(&app);
    tauri::async_runtime::spawn_blocking(move || {
        if should_try_reference(&query) {
            if let Ok(spans) = bible::parse_reference(&query) {
                let found = bible::passage(&bibles, &query, &translation, None);
                let lang = bibles.get(&translation).map(|b| b.info.language.clone()).unwrap_or_else(|| "en".into());
                let interpreted = bible::format_reference(&spans, &lang);
                if !found.slides.is_empty() {
                    return Ok(BibleLookup::Reference {
                        interpreted,
                        passage: PassageView {
                            title: found.title,
                            warning: found.warning,
                            slides: found
                                .slides
                                .into_iter()
                                .map(|s| PassageSlide {
                                    text: s.text,
                                    parallel: s.parallel,
                                    caption: s.caption,
                                    book: s.book,
                                    chapter: s.chapter,
                                    verse: s.verse,
                                    red_letter: s.red_letter,
                                    parallel_red_letter: s.parallel_red_letter,
                                })
                                .collect(),
                        },
                    });
                }
            }
        }
        let target = if all_translations.unwrap_or(false) { None } else { Some(translation.as_str()) };
        let results = bible::search_bibles(&bibles, &query, target, scope.unwrap_or_default(), SEARCH_LIMIT);
        let _ = std::mem::size_of::<SearchHit>();
        Ok(BibleLookup::Search { results })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn bible_outline(app: tauri::AppHandle, translation: String) -> Result<Vec<BookOutline>, String> {
    let bibles = store(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let found = bibles.get(&translation).or_else(|| bibles.fallback(None).and_then(|id| bibles.get(&id)));
        let language = found.as_ref().map(|b| b.info.language.clone()).unwrap_or_default();
        bible::books()
            .iter()
            .enumerate()
            .map(|(i, b)| {
                let counted = found.as_ref().map(|f| f.verse_counts(i as u8)).unwrap_or_default();
                let verses = if counted.is_empty() { vec![0; b.chapters as usize] } else { counted };
                BookOutline { name: b.name(&language).to_string(), short: b.osis.clone(), verses }
            })
            .collect()
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn import_bible(app: tauri::AppHandle) -> Result<Option<BibleInfo>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Import a Bible")
        .add_filter("Bible (OSIS, USFX, Zefania, OpenSong, Beblia, USFM, Pack)", &["xml", "osis", "usfm", "sfm", "zip", "txt", "palto-bible"])
        .pick_file(move |file| {
            let _ = sender.send(file);
        });
    let Some(file) = receiver.await.map_err(|e| e.to_string())? else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    let bibles = store(&app);
    let info = tauri::async_runtime::spawn_blocking(move || bibles.import(&path).map_err(|e| format!("{e:#}")))
        .await
        .map_err(|e| e.to_string())??;
    app.state::<AppState>().send(EngineCommand::RefreshService)?;
    Ok(Some(info))
}

#[tauri::command]
pub fn remove_bible(app: tauri::AppHandle, id: String) -> Result<(), String> {
    store(&app).remove(&id).map_err(|e| format!("{e:#}"))?;
    app.state::<AppState>().send(EngineCommand::RefreshService)
}

#[tauri::command]
pub fn set_bible_versification(app: tauri::AppHandle, id: String, versification: bible::Versification) -> Result<BibleInfo, String> {
    let info = store(&app).set_versification(&id, versification).map_err(|e| format!("{e:#}"))?;
    app.state::<AppState>().send(EngineCommand::RefreshService)?;
    Ok(info)
}

#[tauri::command]
pub fn list_bible_recents(app: tauri::AppHandle) -> Result<Vec<persistence::BibleBookmark>, String> {
    let state = app.state::<AppState>();
    let repo = state.db.lock().map_err(|e| e.to_string())?;
    repo.list_bible_recents(50).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn record_bible_recent(
    app: tauri::AppHandle,
    reference: String,
    translation: String,
    parallel: Option<String>,
    look: Option<String>,
) -> Result<persistence::BibleBookmark, String> {
    let state = app.state::<AppState>();
    let repo = state.db.lock().map_err(|e| e.to_string())?;
    repo.record_bible_recent(&reference, &translation, parallel.as_deref(), look.as_deref(), crate::now_ms())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_bible_recents(app: tauri::AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let repo = state.db.lock().map_err(|e| e.to_string())?;
    repo.clear_bible_recents().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_bible_favourites(app: tauri::AppHandle) -> Result<Vec<persistence::BibleBookmark>, String> {
    let state = app.state::<AppState>();
    let repo = state.db.lock().map_err(|e| e.to_string())?;
    repo.list_bible_favourites().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_bible_favourite(
    app: tauri::AppHandle,
    reference: String,
    translation: String,
    parallel: Option<String>,
    look: Option<String>,
    label: Option<String>,
) -> Result<persistence::BibleBookmark, String> {
    let state = app.state::<AppState>();
    let repo = state.db.lock().map_err(|e| e.to_string())?;
    repo.save_bible_favourite(&reference, &translation, parallel.as_deref(), look.as_deref(), label.as_deref(), crate::now_ms())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_bible_favourite(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let state = app.state::<AppState>();
    let repo = state.db.lock().map_err(|e| e.to_string())?;
    repo.delete_bible_favourite(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_favourite_bibles(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let state = app.state::<AppState>();
    let repo = state.db.lock().map_err(|e| e.to_string())?;
    repo.list_favourite_bibles().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn toggle_favourite_bible(app: tauri::AppHandle, id: String) -> Result<Vec<String>, String> {
    let state = app.state::<AppState>();
    let repo = state.db.lock().map_err(|e| e.to_string())?;
    repo.toggle_favourite_bible(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn step_bible_reference(
    app: tauri::AppHandle,
    reference: String,
    translation: String,
    action: bible::VerseStep,
) -> Result<bible::SteppedPassage, String> {
    let bibles = store(&app);
    tauri::async_runtime::spawn_blocking(move || bible::step_reference(&bibles, &reference, &translation, action).map_err(|e| format!("{e:#}")))
        .await
        .map_err(|e| e.to_string())?
}
