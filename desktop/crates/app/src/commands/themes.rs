use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

use base64::Engine;
use motion::{MotionTemplate, Region};
use protocol::model::{new_id, Theme};
use protocol::EngineCommand;
use render_engine::{Capture, Display, MainScene, MotionSceneInput, OutputRole, Scene};

use crate::AppState;

const PREVIEW_SIZE: (u32, u32) = (640, 360);

static CAPTURE: Mutex<Option<Capture>> = Mutex::new(None);

fn current(state: &AppState) -> Result<Vec<Theme>, String> {
    Ok(state.snapshot.read().map_err(|e| e.to_string())?.themes.clone())
}

#[tauri::command]
pub fn list_themes(state: tauri::State<AppState>) -> Result<Vec<Theme>, String> {
    current(&state)
}

#[tauri::command]
pub fn save_theme(state: tauri::State<AppState>, theme: Theme) -> Result<Theme, String> {
    let id = if theme.id.trim().is_empty() { new_id() } else { theme.id.clone() };
    let name = Some(theme.name.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| "Theme".into());
    let theme = Theme { id, name, ..theme };
    state.send(EngineCommand::SaveTheme { theme: theme.clone() })?;
    Ok(theme)
}

#[tauri::command]
pub fn delete_theme(state: tauri::State<AppState>, theme_id: String) -> Result<(), String> {
    state.send(EngineCommand::DeleteTheme { theme_id })
}

#[tauri::command]
pub fn preview_motion(
    state: tauri::State<AppState>,
    theme_id: Option<String>,
    template: Option<MotionTemplate>,
    region: Region,
    local_time: f32,
    fields: Option<HashMap<String, String>>,
) -> Result<String, String> {
    let template = match template {
        Some(t) => t,
        None => {
            let id = theme_id.ok_or("Pass a template or a theme id")?;
            current(&state)?.into_iter().find(|t| t.id == id).and_then(|t| t.motion).ok_or("That theme has no motion template")?
        }
    };
    let mut merged: HashMap<String, String> = template.fields.iter().map(|f| (f.key.clone(), f.default.clone())).collect();
    merged.extend(fields.unwrap_or_default());
    let fields = merged;
    let scene = MainScene {
        display: Display::Live,
        motion: Some(MotionSceneInput { template, region, region_started_ms: 0, preview_time: Some(local_time.max(0.0)), fields, out_at_ms: None }),
        ..MainScene::default()
    };
    let pixels = {
        let mut slot = CAPTURE.lock().map_err(|e| e.to_string())?;
        if slot.is_none() {
            *slot = Some(Capture::new(OutputRole::Projection).map_err(|e| format!("{e:#}"))?);
        }
        let capture = slot.as_mut().expect("capture created");
        let now = Instant::now();
        capture.set_scene(Scene::Main(scene), now);
        capture.settle(PREVIEW_SIZE, now, std::time::Duration::from_secs(2)).0
    };
    let image = image::RgbaImage::from_raw(PREVIEW_SIZE.0, PREVIEW_SIZE.1, pixels).ok_or("Preview render returned a bad frame")?;
    let mut png = Vec::new();
    image.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
}
