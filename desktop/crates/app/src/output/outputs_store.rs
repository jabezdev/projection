use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use protocol::{MaskShape, OutputDef, OutputKind, OutputsConfig, TestPattern};
use render_engine::{OutputRole, OutputTransform, OverlayPattern, PostMask, PostMaskShape, PostWall};
use tauri::{Emitter, Manager};

use crate::output::displays::{present_output, OutputRoutes, WINDOWED_SIZE};
use crate::output::{attach_output_window, build_output_window, feeds, monitor_window, scene, NativeOutputs};
use crate::settings::{load_or_set_aside, write_atomic};

pub const FILENAME: &str = "outputs.json";

pub struct OutputsStore {
    pub config: Mutex<OutputsConfig>,
    pub path: PathBuf,
    pub patterns: Mutex<HashMap<String, TestPattern>>,
    identify_gen: AtomicU64,
}

impl OutputsStore {
    pub fn load(dir: &Path, now_ms: i64) -> (Self, Option<PathBuf>) {
        let path = dir.join(FILENAME);
        let loaded = load_or_set_aside::<OutputsConfig>(&path, now_ms);
        let repaired = loaded.value.repaired();
        (
            Self {
                config: Mutex::new(repaired),
                path,
                patterns: Mutex::default(),
                identify_gen: AtomicU64::new(0),
            },
            loaded.set_aside,
        )
    }

    pub fn snapshot(&self) -> OutputsConfig {
        self.config.lock().map(|c| c.clone()).unwrap_or_default()
    }

    pub fn get(&self, id: &str) -> Option<OutputDef> {
        self.config.lock().ok()?.get(id).cloned()
    }

    pub fn patterns(&self) -> HashMap<String, TestPattern> {
        self.patterns.lock().map(|p| p.clone()).unwrap_or_default()
    }
}

pub fn role_for_kind(kind: OutputKind) -> OutputRole {
    match kind {
        OutputKind::Stage => OutputRole::Confidence,
        OutputKind::Audience | OutputKind::LowerThird => OutputRole::Projection,
    }
}

pub fn transform_for(def: &OutputDef) -> OutputTransform {
    OutputTransform {
        inset: def.inset as f32,
        mirror: def.mirror,
        mask: PostMask {
            shape: match def.mask.shape {
                MaskShape::None => PostMaskShape::None,
                MaskShape::Rounded => PostMaskShape::Rounded,
                MaskShape::Ellipse => PostMaskShape::Ellipse,
                MaskShape::Arch => PostMaskShape::Arch,
            },
            feather: def.mask.feather as f32,
            top: def.mask.top as f32,
            right: def.mask.right as f32,
            bottom: def.mask.bottom as f32,
            left: def.mask.left as f32,
        },
        wall: def.wall.map(|w| PostWall {
            columns: w.columns,
            rows: w.rows,
            column: w.column,
            row: w.row,
            overlap: w.overlap as f32,
            gamma: w.gamma as f32,
        }),
    }
}

pub fn overlay_pattern(pattern: TestPattern, def: &OutputDef, number: u32, size: (u32, u32)) -> OverlayPattern {
    match pattern {
        TestPattern::None => OverlayPattern::None,
        TestPattern::Identify => OverlayPattern::Identify {
            number,
            name: def.name.clone(),
            resolution: format!("{} x {}", size.0, size.1),
        },
        TestPattern::ColorBars => OverlayPattern::ColorBars,
        TestPattern::Grid => OverlayPattern::Grid { name: def.name.clone() },
        TestPattern::SafeArea => OverlayPattern::SafeArea { name: def.name.clone() },
        TestPattern::White => OverlayPattern::White,
    }
}

#[tauri::command]
pub fn get_outputs(store: tauri::State<OutputsStore>) -> OutputsConfig {
    store.snapshot()
}

#[tauri::command]
pub fn add_output(app: tauri::AppHandle, store: tauri::State<OutputsStore>, kind: OutputKind) -> Result<OutputsConfig, String> {
    let (added, next) = {
        let mut guard = store.config.lock().map_err(|e| e.to_string())?;
        let added = guard.add(kind)?.clone();
        guard.validate()?;
        write_atomic(&store.path, &*guard).map_err(|e| format!("Saving outputs: {e}"))?;
        (added, guard.clone())
    };
    let window = build_output_window(&app, &added.id, &added.window_title(), WINDOWED_SIZE).map_err(|e| e.to_string())?;
    let role = role_for_kind(added.kind);
    attach_output_window(&app, &window, &added.id, role).map_err(|e| format!("{e:#}"))?;
    if let Some(native) = app.try_state::<NativeOutputs>() {
        native.set_transform(&added.id, transform_for(&added));
    }
    sync_after_output_change(&app, &next);
    Ok(next)
}

#[tauri::command]
pub fn add_feed_output(app: tauri::AppHandle, store: tauri::State<OutputsStore>, kind: OutputKind) -> Result<OutputsConfig, String> {
    let (added, next) = {
        let mut guard = store.config.lock().map_err(|e| e.to_string())?;
        let added = guard.add_feed(kind)?.clone();
        guard.validate()?;
        write_atomic(&store.path, &*guard).map_err(|e| format!("Saving outputs: {e}"))?;
        (added, guard.clone())
    };
    feeds::restart(&app, &added).map_err(|e| format!("{e:#}"))?;
    sync_after_output_change(&app, &next);
    Ok(next)
}

#[tauri::command]
pub fn update_output(app: tauri::AppHandle, store: tauri::State<OutputsStore>, output: OutputDef) -> Result<OutputsConfig, String> {
    let output = feeds::with_share_key(output);
    output.validate()?;
    let (old_kind, next) = {
        let mut guard = store.config.lock().map_err(|e| e.to_string())?;
        let old_kind = guard.get(&output.id).map(|o| o.kind).ok_or("That output no longer exists")?;
        guard.replace(output.clone())?;
        guard.validate()?;
        write_atomic(&store.path, &*guard).map_err(|e| format!("Saving outputs: {e}"))?;
        (old_kind, guard.clone())
    };
    if output.is_windowless() {
        feeds::restart(&app, &output).map_err(|e| format!("{e:#}"))?;
    }
    if let Some(window) = app.get_window(&output.id) {
        let _ = window.set_title(&output.window_title());
        let _ = window.set_cursor_visible(!output.hide_cursor);
        if role_for_kind(old_kind) != role_for_kind(output.kind) {
            if let Some(native) = app.try_state::<NativeOutputs>() {
                native.remove_output(&output.id);
            }
            if let Some(monitors) = app.try_state::<monitor_window::Monitors>() {
                monitors.remove(&output.id);
            }
            attach_output_window(&app, &window, &output.id, role_for_kind(output.kind)).map_err(|e| format!("{e:#}"))?;
        }
    }
    if let Some(native) = app.try_state::<NativeOutputs>() {
        native.set_transform(&output.id, transform_for(&output));
    }
    if let Some(routes) = app.try_state::<OutputRoutes>() {
        if routes.is_shown(&output.id) {
            let _ = present_output(&app, &output.id);
        }
    }
    sync_after_output_change(&app, &next);
    Ok(next)
}

#[tauri::command]
pub fn remove_output(app: tauri::AppHandle, store: tauri::State<OutputsStore>, id: String) -> Result<OutputsConfig, String> {
    let next = {
        let mut guard = store.config.lock().map_err(|e| e.to_string())?;
        guard.remove(&id)?;
        write_atomic(&store.path, &*guard).map_err(|e| format!("Saving outputs: {e}"))?;
        guard.clone()
    };
    if let Ok(mut patterns) = store.patterns.lock() {
        patterns.remove(&id);
    }
    if let Some(routes) = app.try_state::<OutputRoutes>() {
        routes.remove_output(&id);
    }
    if let Some(monitors) = app.try_state::<monitor_window::Monitors>() {
        monitors.remove(&id);
    }
    if let Some(native) = app.try_state::<NativeOutputs>() {
        native.remove_output(&id);
    }
    if let Some(window) = app.get_window(&id) {
        let _ = window.destroy();
    }
    sync_after_output_change(&app, &next);
    Ok(next)
}

#[tauri::command]
pub fn set_output_pattern(app: tauri::AppHandle, store: tauri::State<OutputsStore>, output: String, pattern: TestPattern) -> Result<HashMap<String, TestPattern>, String> {
    let config = store.snapshot();
    let index = config.outputs.iter().position(|o| o.id == output).ok_or("Unknown output")?;
    let def = &config.outputs[index];
    {
        let mut map = store.patterns.lock().map_err(|e| e.to_string())?;
        if pattern == TestPattern::None {
            map.remove(&output);
        } else {
            map.insert(output.clone(), pattern);
        }
    }
    apply_pattern(&app, def, index as u32 + 1, pattern);
    let _ = app.emit_to("main", "output:displays-changed", ());
    Ok(store.patterns())
}

#[tauri::command]
pub fn get_output_patterns(store: tauri::State<OutputsStore>) -> HashMap<String, TestPattern> {
    store.patterns()
}

#[tauri::command]
pub fn identify_outputs(app: tauri::AppHandle, store: tauri::State<OutputsStore>) -> Result<(), String> {
    let generation = store.identify_gen.fetch_add(1, Ordering::AcqRel) + 1;
    let config = store.snapshot();
    for (index, def) in config.outputs.iter().enumerate() {
        apply_pattern(&app, def, index as u32 + 1, TestPattern::Identify);
    }
    let handle = app.clone();
    std::thread::Builder::new()
        .name("identify-timer".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_secs(4));
            let Some(store) = handle.try_state::<OutputsStore>() else { return };
            if store.identify_gen.load(Ordering::Acquire) != generation {
                return;
            }
            let config = store.snapshot();
            let saved = store.patterns();
            for (index, def) in config.outputs.iter().enumerate() {
                let pattern = saved.get(&def.id).copied().unwrap_or(TestPattern::None);
                apply_pattern(&handle, def, index as u32 + 1, pattern);
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn apply_pattern(app: &tauri::AppHandle, def: &OutputDef, number: u32, pattern: TestPattern) {
    let Some(native) = app.try_state::<NativeOutputs>() else { return };
    let size = native.canvas_size(&def.id).unwrap_or((1920, 1080));
    native.set_pattern(&def.id, overlay_pattern(pattern, def, number, size));
}

fn sync_after_output_change(app: &tauri::AppHandle, config: &OutputsConfig) {
    if let Some(state) = app.try_state::<crate::AppState>() {
        if state.db.fitter.set_outputs(config) {
            let _ = state.send(protocol::EngineCommand::RefreshService);
        }
    }
    feeds::sync(app, config);
    if let Some(feed) = app.try_state::<scene::SceneFeed>() {
        feed.refresh();
    }
    let _ = app.emit_to("main", "output:list-changed", config);
    let _ = app.emit_to("main", "output:displays-changed", ());
}
