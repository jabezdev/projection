use std::sync::Arc;

use protocol::{CaptureKind, CaptureSource};
use serde::Serialize;

use super::*;

#[derive(Serialize)]
pub struct CaptureMethod {
    name: &'static str,
    label: &'static str,
    system_picker: bool,
}

#[derive(Serialize)]
pub struct CaptureMethods {
    current: Option<&'static str>,
    choice: String,
    methods: Vec<CaptureMethod>,
}

#[tauri::command]
pub fn get_capture_methods(captures: tauri::State<'_, Arc<Captures>>) -> CaptureMethods {
    CaptureMethods {
        current: captures.backend().map(|b| b.name()),
        choice: captures.choice.lock().expect("capture choice poisoned").clone(),
        methods: captures.backends.iter().map(|b| CaptureMethod { name: b.name(), label: b.label(), system_picker: b.system_picker() }).collect(),
    }
}

#[tauri::command]
pub fn set_capture_method(captures: tauri::State<'_, Arc<Captures>>, config: tauri::State<'_, crate::settings::ConfigStore>, name: String) -> Result<(), String> {
    if !name.is_empty() && !captures.backends.iter().any(|b| b.name() == name) {
        return Err(format!("Unknown capture method {name}"));
    }
    config.update(|c| c.capture_method = name.clone())?;
    captures.set_choice(&name);
    Ok(())
}

#[tauri::command]
pub async fn list_capture_sources(captures: tauri::State<'_, Arc<Captures>>) -> Result<Vec<CaptureSource>, String> {
    let backend = captures.backend().ok_or("No screen capture method is available on this computer")?;
    tauri::async_runtime::spawn_blocking(move || backend.sources().map_err(|e| format!("Listing screens and windows: {e:#}")))
        .await
        .map_err(|e| e.to_string())?
}

#[derive(Serialize)]
pub struct InputInfo {
    kind: CaptureKind,
    label: &'static str,
    problem: Option<String>,
}

#[tauri::command]
pub fn get_inputs(captures: tauri::State<'_, Arc<Captures>>) -> Vec<InputInfo> {
    captures.inputs.iter().map(|i| InputInfo { kind: i.kind(), label: i.label(), problem: i.problem() }).collect()
}

#[tauri::command]
pub async fn list_input_sources(captures: tauri::State<'_, Arc<Captures>>, kind: CaptureKind) -> Result<Vec<CaptureSource>, String> {
    let input = captures.input(kind).ok_or("This kind of source is not available on this computer")?;
    if let Some(problem) = input.problem() {
        return Err(problem);
    }
    tauri::async_runtime::spawn_blocking(move || input.sources().map_err(|e| format!("{}: {e:#}", input.label()))).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn pick_capture_source(captures: tauri::State<'_, Arc<Captures>>, kind: CaptureKind) -> Result<Option<CaptureSource>, String> {
    let backend = captures.backend().ok_or("No screen capture method is available on this computer")?;
    tauri::async_runtime::spawn_blocking(move || backend.pick(kind).map_err(|e| format!("{e:#}"))).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn get_capture_status(captures: tauri::State<'_, Arc<Captures>>) -> Vec<CaptureStatus> {
    captures.status()
}

#[tauri::command]
pub fn web_page_key(web: tauri::State<'_, Arc<web::Web>>, id: String, key: String) {
    if let Some(page) = web.page(&id) {
        if key == "reload" {
            page.reload();
        } else {
            page.press(&key);
        }
    }
}

#[tauri::command]
pub fn check_web_address(address: String) -> Result<WebAddress, String> {
    let target = web::parse(&address)?;
    Ok(WebAddress { label: target.label, steps: target.kind.steps(), video: target.kind == web::PageKind::Video })
}

#[derive(Serialize)]
pub struct WebAddress {
    label: String,
    steps: bool,
    video: bool,
}
