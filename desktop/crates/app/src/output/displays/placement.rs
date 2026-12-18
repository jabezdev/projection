use tauri::{Emitter, Manager};

use crate::output::display_names::{display_names, readable_name};
use crate::output::outputs_store::OutputsStore;
use crate::output::NativeOutputs;
use crate::system::awake;

use super::*;

pub fn content_size(window: &tauri::Window, size: tauri::PhysicalSize<u32>) -> serde_json::Value {
    let app = window.app_handle();
    let id = window.label();
    let framed = app.try_state::<NativeOutputs>().and_then(|n| n.canvas_size(id));
    let (width, height) = framed.unwrap_or_else(|| {
        let aspect = app.try_state::<OutputRoutes>().and_then(|routes| routes.values.lock().ok()?.get(id)?.aspect);
        let [_, _, width, height] = render_engine::fit_aspect((size.width, size.height), aspect);
        (width, height)
    });
    serde_json::json!({ "label": id, "width": width, "height": height })
}

pub fn present_output(app: &tauri::AppHandle, output: &str) -> Result<(), String> {
    let placed = place_output(app, output);
    if let Some(awake) = app.try_state::<awake::KeepAwake>() {
        let ids: Vec<String> = app
            .try_state::<OutputsStore>()
            .map(|s| s.snapshot().outputs.into_iter().filter(|o| !o.is_windowless()).map(|o| o.id).collect())
            .unwrap_or_else(|| vec![protocol::MAIN_AUDIENCE.into(), protocol::MAIN_STAGE.into()]);
        let shown = ids.iter().any(|label| app.get_window(label).is_some_and(|w| w.is_visible().unwrap_or(false)));
        awake.set(shown);
    }
    placed
}

pub(super) fn place_output(app: &tauri::AppHandle, output: &str) -> Result<(), String> {
    let window = app.get_window(output).ok_or("Output window unavailable")?;
    let routes = app.state::<OutputRoutes>();
    let monitors = window.available_monitors().map_err(|e| e.to_string())?;
    let names = display_names();
    let order = output_order(app, output);
    let (route, index) = resolve_route(app, &*routes.values.lock().map_err(|e| e.to_string())?, output, order, &monitors, &names);
    let operator = operator_monitor(app, &monitors, &names);
    let outputs = app.state::<NativeOutputs>();
    let hide_cursor = app.try_state::<OutputsStore>().and_then(|s| s.get(output)).is_none_or(|def| def.hide_cursor);
    let _ = window.set_cursor_visible(!hide_cursor);

    let target = index.and_then(|i| monitors.get(i));
    let shown = routes.is_shown(output);
    let effective_canvas = effective_canvas_size(&route, target, index, operator, monitors.len());
    outputs.set_canvas(output, Some(effective_canvas));
    outputs.set_aspect(output, route.aspect);
    update_fitter_size(app, output, effective_canvas, route.aspect);

    let Some(target) = target.filter(|_| shown) else {
        if let Some(g) = route.geometry.filter(|_| shown) {
            window.set_fullscreen(false).map_err(|e| e.to_string())?;
            window.set_decorations(false).map_err(|e| e.to_string())?;
            window.set_size(tauri::PhysicalSize::new(g.width, g.height)).map_err(|e| e.to_string())?;
            window.set_position(tauri::PhysicalPosition::new(g.x, g.y)).map_err(|e| e.to_string())?;
            window.show().map_err(|e| e.to_string())?;
            window.set_skip_taskbar(true).map_err(|e| e.to_string())?;
            outputs.set_shown(output, true);
            if let Ok(size) = window.inner_size() {
                let _ = app.emit_to("main", "output:resized", content_size(&window, size));
            }
            return Ok(());
        }
        outputs.set_shown(output, false);
        return window.hide().map_err(|e| e.to_string());
    };

    if let Some(g) = route.geometry {
        window.set_fullscreen(false).map_err(|e| e.to_string())?;
        window.set_decorations(false).map_err(|e| e.to_string())?;
        window.set_size(tauri::PhysicalSize::new(g.width, g.height)).map_err(|e| e.to_string())?;
        window.set_position(tauri::PhysicalPosition::new(g.x, g.y)).map_err(|e| e.to_string())?;
        window.show().map_err(|e| e.to_string())?;
        window.set_skip_taskbar(true).map_err(|e| e.to_string())?;
        outputs.set_shown(output, true);
        log::info!("{output} output at custom geometry {}x{} ({}, {})", g.width, g.height, g.x, g.y);
    } else {
        let fallback = index.is_some_and(|i| is_single_monitor_fallback(&route, i, operator, monitors.len()));
        let use_fullscreen = route.fullscreen && !fallback;
        let use_decorations = if use_fullscreen { false } else { route.decorations || fallback };
        window.set_fullscreen(use_fullscreen).map_err(|e| e.to_string())?;
        window.set_decorations(use_decorations).map_err(|e| e.to_string())?;
        if !use_fullscreen {
            let (width, height) = if fallback { route.size.unwrap_or(SINGLE_MONITOR_SIZE) } else { route.size.unwrap_or(WINDOWED_SIZE) };
            window.set_size(tauri::PhysicalSize::new(width, height)).map_err(|e| e.to_string())?;
            let pos = if fallback {
                let offset = 40 + (order as i32 * 36);
                tauri::PhysicalPosition::new(target.position().x + offset, target.position().y + offset)
            } else {
                *target.position()
            };
            window.set_position(pos).map_err(|e| e.to_string())?;
        } else {
            window.set_position(*target.position()).map_err(|e| e.to_string())?;
        }
        window.show().map_err(|e| e.to_string())?;
        window.set_skip_taskbar(!use_decorations).map_err(|e| e.to_string())?;
        outputs.set_shown(output, true);
        log_placement(output, target, &names, use_fullscreen, fallback);
    }
    if let Ok(size) = window.inner_size() {
        let _ = app.emit_to("main", "output:resized", content_size(&window, size));
    }
    Ok(())
}

fn effective_canvas_size(
    route: &OutputRoute,
    target: Option<&tauri::Monitor>,
    index: Option<usize>,
    operator: Option<usize>,
    monitor_count: usize,
) -> (u32, u32) {
    if let Some(g) = route.geometry {
        return (g.width, g.height);
    }
    let fallback = index.is_some_and(|i| is_single_monitor_fallback(route, i, operator, monitor_count));
    if route.fullscreen && !fallback {
        target.map_or(WINDOWED_SIZE, |m| (m.size().width, m.size().height))
    } else if fallback {
        route.size.unwrap_or(SINGLE_MONITOR_SIZE)
    } else {
        route.size.unwrap_or(WINDOWED_SIZE)
    }
}

fn update_fitter_size(app: &tauri::AppHandle, output: &str, canvas: (u32, u32), aspect: Option<(u32, u32)>) {
    let [_, _, w, h] = render_engine::fit_aspect(canvas, aspect);
    if w == 0 || h == 0 {
        return;
    }
    if let Some(state) = app.try_state::<crate::AppState>() {
        if state.db.fitter.set_output_size(output, (w, h)) {
            let _ = state.send(protocol::EngineCommand::RefreshService);
        }
    }
    if let Some(feed) = app.try_state::<crate::output::scene::SceneFeed>() {
        feed.refresh();
    }
}

pub(super) fn log_placement(output: &str, target: &tauri::Monitor, names: &Names, fullscreen: bool, fallback: bool) {
    let system = target.name().map(String::as_str);
    let name = readable_name(system, system.and_then(|n| names.get(n)));
    let size = target.size();
    let hz = system.and_then(crate::output::display_names::refresh_rate);
    let rate = hz.map(|hz| format!(", {hz} Hz")).unwrap_or_default();
    let mode = if fallback {
        "windowed fallback on operator screen"
    } else if fullscreen {
        "fullscreen"
    } else {
        "windowed"
    };
    log::info!("{output} output on {name} ({}x{}{rate}, {mode})", size.width, size.height);
    if let Some(hz) = hz.filter(|hz| *hz < 59) {
        log::warn!("{name} refreshes at {hz} Hz, so the {output} output cannot pass {hz} fps; set it to 60 Hz in Windows display settings");
    }
}
