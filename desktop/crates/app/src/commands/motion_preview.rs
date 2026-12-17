use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

use base64::Engine;
use image::ImageFormat;
use motion::{MotionTemplate, Region};
use protocol::model::{compile_layout, Layout};
use render_engine::{Capture, Display, MainScene, MotionSceneInput, OutputRole, Scene};
use serde::Serialize;

use super::themes::current;
use crate::AppState;

const PREVIEW_SIZE: (u32, u32) = (640, 360);
const SAMPLE_SIZE: (u32, u32) = (480, 270);
const SAMPLE_FPS: u32 = 20;
const SAMPLE_MAX_FRAMES: usize = 120;

static CAPTURE: Mutex<Option<Capture>> = Mutex::new(None);

#[derive(Serialize)]
pub struct MotionFrames {
    frames: Vec<String>,
    hold: usize,
    fps: u32,
}

fn merged(template: &MotionTemplate, fields: Option<HashMap<String, String>>) -> HashMap<String, String> {
    let mut merged: HashMap<String, String> = template.fields.iter().map(|f| (f.key.clone(), f.default.clone())).collect();
    merged.extend(fields.unwrap_or_default());
    merged
}

fn scene(template: &MotionTemplate, region: Region, time: f32, fields: &HashMap<String, String>) -> Scene {
    let motion = MotionSceneInput { template: template.clone(), region, region_started_ms: 0, preview_time: Some(time.max(0.0)), fields: fields.clone(), out_at_ms: None, effects: Default::default() };
    Scene::Main(MainScene { display: Display::Live, motion: Some(motion), ..MainScene::default() })
}

fn with_capture<T>(work: impl FnOnce(&mut Capture) -> T) -> Result<T, String> {
    let mut slot = CAPTURE.lock().map_err(|e| e.to_string())?;
    if slot.is_none() {
        *slot = Some(Capture::new(OutputRole::Projection).map_err(|e| format!("{e:#}"))?);
    }
    Ok(work(slot.as_mut().expect("capture created")))
}

fn encode(pixels: Vec<u8>, size: (u32, u32), format: ImageFormat) -> Result<String, String> {
    let image = image::RgbaImage::from_raw(size.0, size.1, pixels).ok_or("Preview render returned a bad frame")?;
    let mut bytes = Vec::new();
    let mime = match format {
        ImageFormat::Jpeg => {
            image::DynamicImage::ImageRgba8(image).to_rgb8().write_to(&mut std::io::Cursor::new(&mut bytes), format).map_err(|e| e.to_string())?;
            "jpeg"
        }
        _ => {
            image.write_to(&mut std::io::Cursor::new(&mut bytes), format).map_err(|e| e.to_string())?;
            "png"
        }
    };
    Ok(format!("data:image/{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

fn times(duration: f32) -> impl Iterator<Item = f32> {
    let count = (duration.max(0.0) * SAMPLE_FPS as f32).ceil() as usize;
    (0..=count).map(move |i| (i as f32 / SAMPLE_FPS as f32).min(duration))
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
    let fields = merged(&template, fields);
    let pixels = with_capture(|capture| {
        let now = Instant::now();
        capture.set_scene(scene(&template, region, local_time, &fields), now);
        capture.settle(PREVIEW_SIZE, now, std::time::Duration::from_secs(2)).0
    })?;
    encode(pixels, PREVIEW_SIZE, ImageFormat::Png)
}

#[tauri::command]
pub fn preview_layout(output: tauri::State<crate::settings::OutputState>, layout: Layout, time: Option<f32>, fields: Option<HashMap<String, String>>) -> Result<String, String> {
    let config = output.config.lock().map_err(|e| e.to_string())?.clone();
    let template = compile_layout(&config, &layout, "preview", "Preview");
    let fields = merged(&template, fields);
    let time = time.unwrap_or(template.duration_in);
    let pixels = with_capture(|capture| {
        let now = Instant::now();
        capture.set_scene(scene(&template, Region::In, time, &fields), now);
        capture.settle(PREVIEW_SIZE, now, std::time::Duration::from_secs(2)).0
    })?;
    encode(pixels, PREVIEW_SIZE, ImageFormat::Png)
}

fn render_frames(template: MotionTemplate, fields: Option<HashMap<String, String>>) -> Result<MotionFrames, String> {
    let fields = merged(&template, fields);
    let steps: Vec<(Region, f32)> = times(template.duration_in)
        .map(|t| (Region::In, t))
        .chain([(Region::Hold, 0.0)])
        .chain(times(template.duration_out).map(|t| (Region::Out, t)))
        .take(SAMPLE_MAX_FRAMES)
        .collect();
    let hold = steps.iter().position(|(r, _)| *r == Region::Hold).unwrap_or(0);
    let raw = with_capture(|capture| {
        steps
            .iter()
            .map(|(region, time)| {
                let now = Instant::now();
                capture.set_scene(scene(&template, *region, *time, &fields), now);
                capture.render(SAMPLE_SIZE, now)
            })
            .collect::<Vec<_>>()
    })?;
    let frames = raw.into_iter().map(|pixels| encode(pixels, SAMPLE_SIZE, ImageFormat::Jpeg)).collect::<Result<Vec<_>, _>>()?;
    Ok(MotionFrames { frames, hold, fps: SAMPLE_FPS })
}

#[tauri::command]
pub async fn preview_motion_frames(template: MotionTemplate, fields: Option<HashMap<String, String>>) -> Result<MotionFrames, String> {
    tauri::async_runtime::spawn_blocking(move || render_frames(template, fields)).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_play_in_hold_and_out() {
        let template = motion::presets::all().into_iter().find(|t| t.name == "Per-word fade-up").expect("preset");
        let set = render_frames(template.clone(), None).expect("frames");
        assert_eq!(set.hold, (template.duration_in * SAMPLE_FPS as f32).ceil() as usize + 1);
        assert!(set.frames.iter().all(|f| f.starts_with("data:image/jpeg;base64,")));
        assert_ne!(set.frames[0], set.frames[set.hold], "first frame differs from the held frame");
        assert!(set.frames[set.hold].len() > set.frames[0].len(), "held frame shows text");
    }
}
