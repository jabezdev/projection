use std::collections::HashSet;

use serde::Serialize;
use tauri::Manager;

use super::dialogs::open_files;
use crate::{now_ms, AppState};

#[derive(Serialize, Default)]
pub struct Problem {
    name: String,
    detail: String,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    imported: Vec<String>,
    skipped: Vec<Problem>,
    failed: Vec<Problem>,
    notes: Vec<Problem>,
}

fn fingerprint(song: &protocol::model::Song) -> String {
    interchange::fingerprint(&song.title, &song.current.sections.iter().map(|s| s.lyrics.as_str()).collect::<Vec<_>>())
}

pub fn import_paths(db: &persistence::Repository, paths: &[std::path::PathBuf], now: i64) -> anyhow::Result<ImportReport> {
    let mut report = ImportReport::default();
    let mut known: HashSet<String> = db.list_library(false)?.iter().map(fingerprint).collect();
    for path in paths {
        for parsed in interchange::read_path(path) {
            let song = match parsed.result.and_then(|draft| {
                let notes = draft.notes.clone();
                draft.into_song().map(|song| (song, notes)).map_err(|e| format!("{e:#}"))
            }) {
                Ok((song, notes)) => {
                    notes.into_iter().for_each(|detail| report.notes.push(Problem { name: parsed.source.clone(), detail }));
                    song
                }
                Err(detail) => {
                    report.failed.push(Problem { name: parsed.source, detail });
                    continue;
                }
            };
            if !known.insert(fingerprint(&song)) {
                report.skipped.push(Problem { name: song.title, detail: "Already in the library with the same words.".into() });
                continue;
            }
            db.insert_song(&song, now)?;
            report.imported.push(song.title);
        }
    }
    Ok(report)
}

#[tauri::command]
pub async fn import_songs(app: tauri::AppHandle) -> Result<Option<ImportReport>, String> {
    let filters = [("Song files", interchange::EXTENSIONS.as_slice()), ("All files", ["*"].as_slice())];
    let paths = open_files(&app, "Import songs", &filters).await?;
    if paths.is_empty() {
        return Ok(None);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let db = app.state::<AppState>().db.clone();
        let db = db.lock().map_err(|e| e.to_string())?;
        import_paths(&db, &paths, now_ms()).map(Some).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanedLyrics {
    title: Option<String>,
    key: Option<String>,
    authors: Vec<String>,
    copyright: Option<String>,
    ccli: Option<String>,
    sheet: String,
    notes: Vec<String>,
}

#[tauri::command]
pub fn clean_lyrics(text: String) -> CleanedLyrics {
    let cleaned = interchange::clean(&text);
    CleanedLyrics {
        title: cleaned.title,
        key: cleaned.key,
        authors: cleaned.credits.authors.into_iter().map(|a| a.name).collect(),
        copyright: cleaned.credits.copyright,
        ccli: cleaned.credits.ccli,
        sheet: cleaned.sheet,
        notes: cleaned.notes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn songs_are_imported_once_and_problems_are_listed() {
        let dir = std::env::temp_dir().join(format!("palto-import-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.txt"), "Title: Grace\n\nVerse 1\nAmazing grace\nG   D\nHow sweet").unwrap();
        std::fs::write(dir.join("b.cho"), "{title: grace}\n{sov}\nAmazing grace\nHow sweet\n{eov}").unwrap();
        std::fs::write(dir.join("c.docx"), "x").unwrap();
        std::fs::write(dir.join("d.txt"), "   ").unwrap();
        let db = persistence::Repository::new(":memory:").unwrap();
        let paths: Vec<_> = ["a.txt", "b.cho", "c.docx", "d.txt"].iter().map(|n| dir.join(n)).collect();
        let report = import_paths(&db, &paths, 1).unwrap();
        assert_eq!(report.imported, ["Grace"]);
        assert_eq!(report.skipped.len(), 1);
        assert_eq!(report.failed.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["c.docx", "d.txt"]);
        assert_eq!(report.notes.len(), 1);
        assert_eq!(db.list_library(false).unwrap().len(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn pasted_text_is_cleaned_for_the_editor() {
        let cleaned = clean_lyrics("Chorus\nG  C\nSing".into());
        assert_eq!(cleaned.sheet, "[Chorus]\nSing");
        assert_eq!(cleaned.notes.len(), 1);
    }
}
