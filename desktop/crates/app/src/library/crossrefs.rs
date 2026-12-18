use std::sync::Arc;

use bible::Bibles;
use serde::Serialize;
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

use super::bibles::BibleStore;

const PREVIEW: usize = 140;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrossReference {
    reference: String,
    text: String,
    book: u8,
    chapter: u16,
    verse: u16,
    votes: i32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrossReferences {
    available: bool,
    items: Vec<CrossReference>,
}

fn store(app: &tauri::AppHandle) -> Arc<Bibles> {
    app.state::<BibleStore>().0.clone()
}

fn preview(text: &str) -> String {
    if text.chars().count() <= PREVIEW {
        return text.to_string();
    }
    format!("{}…", text.chars().take(PREVIEW).collect::<String>().trim_end())
}

pub fn lookup(bibles: &Bibles, translation: &str, book: u8, chapter: u16, verse: u16) -> CrossReferences {
    let Some(refs) = bibles.cross_references() else { return CrossReferences { available: false, items: Vec::new() } };
    let found = bibles.get(translation).or_else(|| bibles.fallback(None).and_then(|id| bibles.get(&id)));
    let language = found.as_ref().map(|b| b.info.language.clone()).unwrap_or_default();
    let items = refs
        .of(book, chapter, verse)
        .iter()
        .map(|link| {
            let (chapter, verse) = link.span.from;
            let text = found.as_ref().and_then(|b| b.chapter(link.span.book, chapter).iter().find(|v| v.verse == verse).map(|v| preview(&v.text))).unwrap_or_default();
            CrossReference { reference: bible::format_reference(&[link.span], &language), text, book: link.span.book, chapter, verse, votes: link.votes }
        })
        .collect();
    CrossReferences { available: true, items }
}

#[tauri::command]
pub async fn bible_cross_references(app: tauri::AppHandle, translation: String, book: u8, chapter: u16, verse: u16) -> Result<CrossReferences, String> {
    let bibles = store(&app);
    tauri::async_runtime::spawn_blocking(move || lookup(&bibles, &translation, book, chapter, verse)).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub fn has_cross_references(app: tauri::AppHandle) -> bool {
    store(&app).has_cross_references()
}

#[tauri::command]
pub async fn import_cross_references(app: tauri::AppHandle) -> Result<bool, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog().file().set_title("Import cross references").add_filter("Cross reference list", &["txt", "tsv"]).pick_file(move |file| {
        let _ = sender.send(file);
    });
    let Some(file) = receiver.await.map_err(|e| e.to_string())? else { return Ok(false) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    let bibles = store(&app);
    tauri::async_runtime::spawn_blocking(move || bibles.import_cross_references(&path).map_err(|e| format!("{e:#}")))
        .await
        .map_err(|e| e.to_string())??;
    Ok(true)
}

#[tauri::command]
pub fn remove_cross_references(app: tauri::AppHandle) -> Result<(), String> {
    store(&app).remove_cross_references().map_err(|e| format!("{e:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_come_with_a_name_and_the_first_verse_text() {
        let dir = std::env::temp_dir().join(format!("palto-xref-app-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let list = dir.join("list.txt");
        std::fs::write(&list, "Gen.1.1\tJohn.1.1-John.1.3\t120\n").unwrap();
        let bibles = Bibles::new(Some(dir.join("bibles")));
        assert!(!lookup(&bibles, "kjv", 0, 1, 1).available);
        bibles.import_cross_references(&list).unwrap();
        let found = lookup(&bibles, "kjv", 0, 1, 1);
        assert!(found.available);
        assert_eq!(found.items[0].reference, "John 1:1–3");
        assert!(found.items[0].text.starts_with("In the beginning was the Word"));
        assert_eq!((found.items[0].book, found.items[0].chapter, found.items[0].verse, found.items[0].votes), (42, 1, 1, 120));
        assert!(lookup(&bibles, "kjv", 0, 1, 2).items.is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
