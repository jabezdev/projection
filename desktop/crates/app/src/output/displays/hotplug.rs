use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tauri::{Emitter, Manager};

use crate::output::display_names::display_names;
use crate::output::outputs_store::OutputsStore;

use super::*;

const POLL_INTERVAL: Duration = Duration::from_millis(900);

#[derive(Debug, Default, PartialEq, Eq)]
pub struct HotplugDiff {
    pub disconnected: Vec<String>,
    pub reconnected: Vec<String>,
}

pub fn reconcile_hotplug(
    output_ids: &[String],
    saved: &BTreeMap<String, OutputRoute>,
    shown: &BTreeSet<String>,
    suspended: &BTreeSet<String>,
    candidates: &[OutputRoute],
) -> HotplugDiff {
    let mut diff = HotplugDiff::default();
    for id in output_ids {
        let Some(route) = saved.get(id) else { continue };
        if route.geometry.is_some() {
            continue;
        }
        let connected = matching_route(route, candidates).is_some();
        if shown.contains(id) && !connected {
            diff.disconnected.push(id.clone());
        } else if suspended.contains(id) && connected {
            diff.reconnected.push(id.clone());
        }
    }
    diff
}

pub struct HotplugWatcher {
    running: Arc<AtomicBool>,
}

impl HotplugWatcher {
    pub fn start(app: tauri::AppHandle) -> Self {
        let running = Arc::new(AtomicBool::new(true));
        let flag = running.clone();
        let _ = std::thread::Builder::new().name("display-hotplug".into()).spawn(move || {
            let mut last_signature: Option<Vec<MonitorSig>> = None;
            while flag.load(Ordering::Acquire) {
                std::thread::sleep(POLL_INTERVAL);
                if !flag.load(Ordering::Acquire) {
                    break;
                }
                let Some(window) = app.get_webview_window("main") else { continue };
                let Ok(monitors) = window.available_monitors() else { continue };
                let names = display_names();
                let candidates: Vec<OutputRoute> = monitors.iter().map(|m| monitor_route(m, &names)).collect();
                let sig: Vec<MonitorSig> = candidates
                    .iter()
                    .map(|c| (c.device.clone(), c.name.clone(), c.x, c.y, c.width, c.height))
                    .collect();
                if last_signature.as_ref() == Some(&sig) {
                    continue;
                }
                let first = last_signature.is_none();
                last_signature = Some(sig);
                if first {
                    continue;
                }
                apply_hotplug(&app, &candidates);
            }
        });
        Self { running }
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::Release);
    }
}

type MonitorSig = (Option<String>, Option<String>, i32, i32, u32, u32);

fn apply_hotplug(app: &tauri::AppHandle, candidates: &[OutputRoute]) {
    let Some(routes) = app.try_state::<OutputRoutes>() else { return };
    let outputs_cfg = app.try_state::<OutputsStore>().map(|s| s.snapshot()).unwrap_or_default();
    let ids: Vec<String> = outputs_cfg.outputs.iter().filter(|o| !o.is_windowless()).map(|o| o.id.clone()).collect();
    let diff = {
        let Ok(saved) = routes.values.lock() else { return };
        let Ok(shown) = routes.shown.lock() else { return };
        let Ok(suspended) = routes.suspended.lock() else { return };
        reconcile_hotplug(&ids, &saved, &shown, &suspended, candidates)
    };
    let name_of = |id: &str| outputs_cfg.get(id).map_or_else(|| id.to_string(), |o| o.name.clone());
    for id in &diff.disconnected {
        routes.suspend(id);
        let _ = present_output(app, id);
        let name = name_of(id);
        log::warn!("{name} display disconnected; pausing output until it returns");
        let _ = app.emit_to("main", "output:hotplug", serde_json::json!({
            "kind": "disconnected",
            "outputId": id,
            "outputName": name,
        }));
    }
    for id in &diff.reconnected {
        routes.set_shown(id, true);
        let _ = present_output(app, id);
        let name = name_of(id);
        log::info!("{name} display reconnected; restoring output");
        let _ = app.emit_to("main", "output:hotplug", serde_json::json!({
            "kind": "reconnected",
            "outputId": id,
            "outputName": name,
        }));
    }
    let _ = app.emit("output:shown", routes.any_shown());
    let _ = app.emit_to("main", "output:displays-changed", ());
}
