use std::sync::Arc;

use protocol::CaptureKind;
use tauri::Manager;

use super::report::Report;
use crate::capture::Captures;

pub fn sources(report: &mut Report, app: &tauri::AppHandle) {
    let Some(captures) = app.try_state::<Arc<Captures>>() else { return };
    if let Some(cameras) = captures.input(CaptureKind::Camera) {
        match cameras.sources() {
            Ok(list) if list.is_empty() => report.info("Cameras and capture cards: none connected"),
            Ok(list) => report.ok(format!("Cameras and capture cards: {}", list.into_iter().map(|s| s.name).collect::<Vec<_>>().join(", "))),
            Err(e) => report.warn(format!("Cameras cannot be listed: {e:#}")),
        }
    }
    if let Some(ndi) = captures.input(CaptureKind::Ndi) {
        match ndi.problem() {
            Some(_) => report.info("NDI sources: the NDI runtime is not installed (install the free NDI Tools to receive NDI)"),
            None => report.ok("NDI sources: the NDI runtime is installed"),
        }
    }
}
