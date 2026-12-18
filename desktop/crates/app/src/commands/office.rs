use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

use super::pdf::ChosenPdf;

const LARGEST_DECK: u64 = 200 * 1024 * 1024;

#[derive(Serialize)]
pub struct ChosenDocument {
    name: String,
    notes: String,
}

#[derive(Serialize)]
pub struct TextDocument {
    title: String,
    steps: Vec<String>,
    notes: String,
    left_out: usize,
}

async fn pick(app: &tauri::AppHandle, title: &str, filter: &str, extensions: &[&str]) -> Result<Option<PathBuf>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog().file().set_title(title).add_filter(filter, extensions).pick_file(move |file| { let _ = sender.send(file); });
    let Some(file) = receiver.await.map_err(|e| e.to_string())? else { return Ok(None) };
    file.into_path().map(Some).map_err(|e| e.to_string())
}

fn stem(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Slides".into())
}

fn cache(app: &tauri::AppHandle, folder: &str) -> Result<PathBuf, String> {
    Ok(app.path().app_cache_dir().map_err(|e| e.to_string())?.join(folder))
}

fn keep_pdf(app: &tauri::AppHandle, pdf: PathBuf) -> Result<(), String> {
    *app.state::<ChosenPdf>().0.lock().map_err(|e| e.to_string())? = Some(pdf);
    Ok(())
}

#[tauri::command]
pub async fn choose_office_document(app: tauri::AppHandle) -> Result<Option<ChosenDocument>, String> {
    let extensions = ["pptx", "ppt", "ppsx", "pps", "pptm", "odp", "docx", "doc", "rtf", "odt"];
    let Some(path) = pick(&app, "Import slides or a document as pictures", "PowerPoint, Word, Impress and Writer files", &extensions).await? else { return Ok(None) };
    let directory = cache(&app, "office-pdf")?;
    let (pdf, document) = tauri::async_runtime::spawn_blocking(move || {
        let notes = office::read_text(&path).map(|imported| imported.notes).unwrap_or_default();
        let (pdf, engine) = office::convert_to_pdf(&path, &directory, office::available())?;
        log::info!("Turned {} into pictures with {}", path.display(), engine.name());
        Ok::<_, String>((pdf, ChosenDocument { name: stem(&path), notes }))
    })
    .await
    .map_err(|e| e.to_string())??;
    keep_pdf(&app, pdf)?;
    Ok(Some(document))
}

#[tauri::command]
pub async fn import_document_text(app: tauri::AppHandle) -> Result<Option<TextDocument>, String> {
    let Some(path) = pick(&app, "Import the text of a PowerPoint or Word file", "PowerPoint and Word files", &["pptx", "pptm", "ppsx", "docx", "docm"]).await? else { return Ok(None) };
    let document = tauri::async_runtime::spawn_blocking(move || {
        let imported = office::read_text(&path).map_err(|e| format!("Reading {}: {e:#}", path.display()))?;
        Ok::<_, String>(TextDocument { title: stem(&path), steps: imported.slides, notes: imported.notes, left_out: imported.left_out })
    })
    .await
    .map_err(|e| e.to_string())??;
    if document.steps.is_empty() {
        return Err("This file has no text to import. Import it as pictures instead".into());
    }
    Ok(Some(document))
}

#[tauri::command]
pub async fn import_google_slides(app: tauri::AppHandle, address: String) -> Result<ChosenDocument, String> {
    let url = office::export_url(&address)?;
    let client = reqwest::Client::builder().connect_timeout(Duration::from_secs(10)).timeout(Duration::from_secs(120)).build().map_err(|e| e.to_string())?;
    let response = client.get(url).send().await.map_err(|e| format!("Could not reach Google Slides ({e}). Check the internet connection and try again"))?;
    if !response.status().is_success() {
        return Err(format!("Google would not send this deck (it answered {}). Open Share, choose Anyone with the link, and try again", response.status()));
    }
    if response.content_length().is_some_and(|n| n > LARGEST_DECK) {
        return Err("This deck is larger than 200 MB. Export it as a PDF from Google Slides and import that file instead".into());
    }
    let name = response.headers().get(reqwest::header::CONTENT_DISPOSITION).and_then(|v| v.to_str().ok()).and_then(office::file_name).unwrap_or_else(|| "Google Slides deck".into());
    let bytes = response.bytes().await.map_err(|e| format!("The download from Google stopped ({e}). Try again"))?;
    if !office::is_pdf(&bytes) {
        return Err("Google asked for a sign-in instead of sending the deck. Open Share, choose Anyone with the link (Viewer), and try again".into());
    }
    let directory = cache(&app, "google-slides")?;
    let pdf = directory.join(format!("{}.pdf", uuid::Uuid::new_v4()));
    let target = pdf.clone();
    tauri::async_runtime::spawn_blocking(move || std::fs::create_dir_all(&directory).and_then(|()| std::fs::write(&target, &bytes)).map_err(|e| format!("Saving the deck: {e}")))
        .await
        .map_err(|e| e.to_string())??;
    keep_pdf(&app, pdf)?;
    Ok(ChosenDocument { name, notes: String::new() })
}
