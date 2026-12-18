use std::sync::Arc;

use office::State;
use protocol::{CaptureKind, CaptureSource};
use tauri_plugin_dialog::DialogExt;

use super::{parse_step, Slideshow};

#[tauri::command]
pub fn slideshow_step(slideshow: tauri::State<'_, Arc<Slideshow>>, id: String, step: String) -> Result<(), String> {
    let step = parse_step(&step).ok_or("Unknown slide show step")?;
    slideshow.deck(&id).ok_or("The slide show is not running")?.send(step);
    Ok(())
}

#[tauri::command]
pub fn slideshow_state(slideshow: tauri::State<'_, Arc<Slideshow>>, id: String) -> Option<State> {
    slideshow.deck(&id).map(|deck| deck.state())
}

#[tauri::command]
pub async fn choose_slideshow(app: tauri::AppHandle) -> Result<Option<CaptureSource>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog().file().set_title("Choose a PowerPoint file").add_filter("PowerPoint", &["pptx", "ppt", "ppsx", "pps", "pptm", "ppsm"]).pick_file(move |file| { let _ = sender.send(file); });
    let Some(file) = receiver.await.map_err(|e| e.to_string())? else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Slide show".into());
    Ok(Some(CaptureSource::new(CaptureKind::Slideshow, path.to_string_lossy().into_owned(), name)))
}
