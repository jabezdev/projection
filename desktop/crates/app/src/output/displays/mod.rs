use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use protocol::OutputGeometry;
use serde::{Deserialize, Serialize};
use tauri::Manager;

mod commands;
pub mod hotplug;
mod matching;
mod placement;

pub use commands::*;
pub use placement::*;
use matching::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OutputRoute {
    pub name: Option<String>,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    #[serde(default = "yes")]
    pub fullscreen: bool,
    #[serde(default)]
    pub size: Option<(u32, u32)>,
    #[serde(default)]
    pub aspect: Option<(u32, u32)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geometry: Option<OutputGeometry>,
    #[serde(default)]
    pub decorations: bool,
    #[serde(default)]
    pub allow_operator_fullscreen: bool,
}

fn yes() -> bool {
    true
}

pub const WINDOWED_SIZE: (u32, u32) = (1280, 720);
pub const SINGLE_MONITOR_SIZE: (u32, u32) = (960, 540);

pub struct OutputRoutes {
    pub values: Mutex<BTreeMap<String, OutputRoute>>,
    pub path: std::path::PathBuf,
    pub shown: Mutex<BTreeSet<String>>,
    pub suspended: Mutex<BTreeSet<String>>,
}

impl OutputRoutes {
    pub fn new(values: BTreeMap<String, OutputRoute>, path: std::path::PathBuf) -> Self {
        Self { values: Mutex::new(values), path, shown: Mutex::default(), suspended: Mutex::default() }
    }

    pub fn is_shown(&self, output: &str) -> bool {
        self.shown.lock().is_ok_and(|shown| shown.contains(output))
    }

    pub fn is_suspended(&self, output: &str) -> bool {
        self.suspended.lock().is_ok_and(|set| set.contains(output))
    }

    pub fn any_shown(&self) -> bool {
        self.shown.lock().is_ok_and(|shown| !shown.is_empty())
    }

    pub fn set_shown(&self, output: &str, shown: bool) {
        if let Ok(mut set) = self.shown.lock() {
            if shown {
                set.insert(output.to_string());
            } else {
                set.remove(output);
            }
        }
        if let Ok(mut suspended) = self.suspended.lock() {
            suspended.remove(output);
        }
    }

    pub fn suspend(&self, output: &str) {
        if let Ok(mut set) = self.shown.lock() {
            set.remove(output);
        }
        if let Ok(mut suspended) = self.suspended.lock() {
            suspended.insert(output.to_string());
        }
    }

    pub fn remove_output(&self, output: &str) {
        self.set_shown(output, false);
        if let Ok(mut values) = self.values.lock() {
            if values.remove(output).is_some() {
                let _ = crate::settings::write_atomic(&self.path, &*values);
            }
        }
    }

    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn wants_fullscreen_now(&self, app: &tauri::AppHandle, output: &str) -> bool {
        let Some(window) = app.get_webview_window("main") else { return false };
        let Ok(monitors) = window.available_monitors() else { return false };
        let names = crate::output::display_names::display_names();
        let Ok(saved) = self.values.lock() else { return false };
        let order = output_order(app, output);
        let (route, index) = resolve_route(app, &saved, output, order, &monitors, &names);
        let operator = operator_monitor(app, &monitors, &names);
        route.fullscreen
            && route.geometry.is_none()
            && index.is_some_and(|i| !is_single_monitor_fallback(&route, i, operator, monitors.len()))
    }
}

pub(super) fn output_order(app: &tauri::AppHandle, output: &str) -> usize {
    app.try_state::<crate::output::outputs_store::OutputsStore>()
        .and_then(|store| store.snapshot().outputs.iter().position(|o| o.id == output))
        .unwrap_or_else(|| if output == protocol::MAIN_AUDIENCE { 0 } else { 1 })
}

pub fn is_single_monitor_fallback(route: &OutputRoute, target_index: usize, operator: Option<usize>, monitor_count: usize) -> bool {
    route.fullscreen
        && route.geometry.is_none()
        && !route.allow_operator_fullscreen
        && (monitor_count <= 1 || operator == Some(target_index))
}

#[cfg(test)]
mod tests;
