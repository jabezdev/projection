use protocol::{OutputGeometry, TestPattern};
use serde::Serialize;
use tauri::{Emitter, Manager};

use crate::output::display_names::{aspect_label, display_names, readable_name, system_number};
use crate::output::outputs_store::{role_for_kind, OutputsStore};
use crate::output::{monitor_window, scene, NativeOutputs};
use crate::settings;

use super::*;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputDisplay {
    monitor: Option<usize>,
    shown: bool,
    suspended: bool,
    fullscreen: bool,
    size: Option<(u32, u32)>,
    aspect: Option<(u32, u32)>,
    geometry: Option<OutputGeometry>,
    decorations: bool,
    allow_operator_fullscreen: bool,
    single_monitor_fallback: bool,
    pattern: TestPattern,
}

#[derive(Serialize)]
pub struct MonitorInfo {
    pub(super) key: String,
    pub(super) name: String,
    pub(super) connector: Option<&'static str>,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) aspect: String,
    pub(super) operator: bool,
}

#[derive(Serialize)]
pub struct OutputDisplays {
    monitors: Vec<MonitorInfo>,
    shown: bool,
    outputs: std::collections::BTreeMap<String, OutputDisplay>,
}

pub(super) fn monitor_key(index: usize, monitor: &tauri::Monitor) -> String {
    format!("{index}|{}|{}x{}", monitor.name().map(String::as_str).unwrap_or(""), monitor.size().width, monitor.size().height)
}

pub(super) fn monitor_infos(monitors: &[tauri::Monitor], names: &Names, operator: Option<usize>) -> Vec<MonitorInfo> {
    let readable: Vec<String> = monitors.iter().map(|m| readable_name(m.name().map(String::as_str), m.name().and_then(|n| names.get(n)))).collect();
    monitors
        .iter()
        .enumerate()
        .map(|(index, monitor)| {
            let mut name = readable[index].clone();
            if readable.iter().filter(|other| **other == name).count() > 1 {
                let number = monitor.name().and_then(|n| system_number(n)).unwrap_or(index as u32 + 1);
                name = format!("{name} (Display {number})");
            }
            let info = monitor.name().and_then(|n| names.get(n));
            let (width, height) = (monitor.size().width, monitor.size().height);
            MonitorInfo {
                key: monitor_key(index, monitor),
                name,
                connector: info.and_then(|i| i.connector),
                width,
                height,
                aspect: aspect_label(width, height),
                operator: operator == Some(index),
            }
        })
        .collect()
}

#[tauri::command]
pub fn get_output_displays(app: tauri::AppHandle, routes: tauri::State<OutputRoutes>, store: tauri::State<OutputsStore>) -> Result<OutputDisplays, String> {
    let window = app.get_webview_window("main").ok_or("Control window unavailable")?;
    let monitors = window.available_monitors().map_err(|e| e.to_string())?;
    let names = display_names();
    let saved = routes.values.lock().map_err(|e| e.to_string())?;
    let operator = operator_monitor(&app, &monitors, &names);
    let patterns = store.patterns();
    let config = store.snapshot();
    let outputs = config
        .outputs
        .iter()
        .enumerate()
        .filter(|(_, def)| !def.is_windowless())
        .map(|(order, def)| {
            let id = def.id.as_str();
            let (route, monitor) = resolve_route(&app, &saved, id, order, &monitors, &names);
            let fallback = monitor.is_some_and(|i| is_single_monitor_fallback(&route, i, operator, monitors.len()));
            let has_target = monitor.is_some() || route.geometry.is_some();
            (
                id.to_string(),
                OutputDisplay {
                    monitor,
                    shown: has_target && routes.is_shown(id),
                    suspended: routes.is_suspended(id),
                    fullscreen: route.fullscreen,
                    size: route.size,
                    aspect: route.aspect,
                    geometry: route.geometry,
                    decorations: route.decorations,
                    allow_operator_fullscreen: route.allow_operator_fullscreen,
                    single_monitor_fallback: fallback,
                    pattern: patterns.get(id).copied().unwrap_or(TestPattern::None),
                },
            )
        })
        .collect();
    Ok(OutputDisplays { monitors: monitor_infos(&monitors, &names, operator), shown: routes.any_shown(), outputs })
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn set_output_display(
    app: tauri::AppHandle,
    routes: tauri::State<OutputRoutes>,
    store: tauri::State<OutputsStore>,
    output: String,
    monitor: usize,
    key: String,
    fullscreen: bool,
    size: Option<(u32, u32)>,
    aspect: Option<(u32, u32)>,
    geometry: Option<OutputGeometry>,
    decorations: Option<bool>,
    allow_operator_fullscreen: Option<bool>,
) -> Result<OutputDisplays, String> {
    if store.get(&output).is_none() {
        return Err("Unknown output".into());
    }
    if size.is_some_and(|(w, h)| w == 0 || h == 0) || aspect.is_some_and(|(w, h)| w == 0 || h == 0) {
        return Err("Sizes and aspect ratios must not be zero".into());
    }
    if let Some(g) = geometry {
        g.validate()?;
    }
    let window = app.get_webview_window("main").ok_or("Control window unavailable")?;
    let monitors = window.available_monitors().map_err(|e| e.to_string())?;
    let target = monitors.get(monitor).ok_or("Display is no longer connected")?;
    if key != monitor_key(monitor, target) {
        return Err("The connected displays changed. Choose the display again.".into());
    }
    {
        let names = display_names();
        let mut saved = routes.values.lock().map_err(|e| e.to_string())?;
        let previous = saved.get(&output).cloned();
        let base = monitor_route(target, &names);
        saved.insert(
            output.clone(),
            OutputRoute {
                fullscreen,
                size,
                aspect,
                geometry,
                decorations: decorations.unwrap_or_else(|| previous.as_ref().is_some_and(|p| p.decorations)),
                allow_operator_fullscreen: allow_operator_fullscreen.unwrap_or_else(|| previous.as_ref().is_some_and(|p| p.allow_operator_fullscreen)),
                ..base
            },
        );
        settings::write_atomic(&routes.path, &*saved).map_err(|e| e.to_string())?;
    }
    present_output(&app, &output)?;
    get_output_displays(app, routes, store)
}

pub fn show_outputs_if_requested(app: &tauri::AppHandle) {
    if std::env::var("PALTO_SHOW_OUTPUTS").as_deref() != Ok("1") {
        return;
    }
    let routes = app.state::<OutputRoutes>();
    let ids: Vec<String> = app
        .try_state::<OutputsStore>()
        .map(|s| s.snapshot().outputs.into_iter().filter(|o| !o.is_windowless()).map(|o| o.id).collect())
        .unwrap_or_else(|| vec![protocol::MAIN_AUDIENCE.into(), protocol::MAIN_STAGE.into()]);
    for output in &ids {
        routes.set_shown(output, true);
        if let Err(e) = present_output(app, output) {
            log::warn!("Showing {output}: {e}");
        }
    }
    let _ = app.emit("output:shown", routes.any_shown());
}

#[tauri::command]
pub fn set_output_shown(
    app: tauri::AppHandle,
    routes: tauri::State<OutputRoutes>,
    store: tauri::State<OutputsStore>,
    output: String,
    shown: bool,
) -> Result<OutputDisplays, String> {
    if store.get(&output).is_none() {
        return Err("Unknown output".into());
    }
    routes.set_shown(&output, shown);
    let presented = present_output(&app, &output);
    let _ = app.emit("output:shown", routes.any_shown());
    presented?;
    get_output_displays(app, routes, store)
}

#[tauri::command]
pub fn get_output_preview(previews: tauri::State<crate::output::PreviewStore>, target: String) -> Result<tauri::ipc::Response, String> {
    previews.jpeg(&target).map(tauri::ipc::Response::new).ok_or_else(|| format!("No {target} preview yet"))
}

#[tauri::command]
pub fn set_output_monitor(
    app: tauri::AppHandle,
    store: tauri::State<OutputsStore>,
    target: String,
    rect: Option<monitor_window::Rect>,
) -> Result<bool, String> {
    let def = store.get(&target).ok_or_else(|| format!("Unknown output {target}"))?;
    let role = role_for_kind(def.kind);
    Ok(app.try_state::<monitor_window::Monitors>().is_some_and(|monitors| monitors.place(&app, &target, role, rect)))
}

#[tauri::command]
pub fn preview_output_style(outputs: tauri::State<NativeOutputs>, config: protocol::OutputConfig) -> Result<(), String> {
    config.validate()?;
    outputs.preview_style(render_engine::Scene::Main(scene::style_sample_scene(&config)));
    outputs.preview_style(render_engine::Scene::Confidence(scene::confidence_sample_scene(&config)));
    Ok(())
}

#[tauri::command]
pub fn get_output_sizes(app: tauri::AppHandle, store: tauri::State<OutputsStore>) -> serde_json::Value {
    let mut sizes = serde_json::Map::new();
    for def in store.snapshot().outputs {
        if let Some(window) = app.get_window(&def.id) {
            if let Ok(size) = window.inner_size() {
                sizes.insert(def.id, content_size(&window, size));
            }
        }
    }
    serde_json::Value::Object(sizes)
}
