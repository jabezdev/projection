use std::sync::Arc;

use protocol::CaptureKind;
use tauri::Manager;

use super::report::Report;
use crate::capture::Captures;

pub fn office(report: &mut Report) {
    let found = office::available();
    let names: Vec<&str> = [(found.powerpoint, "PowerPoint"), (found.word, "Word"), (found.libreoffice, "LibreOffice")].into_iter().filter(|(here, _)| *here).map(|(_, name)| name).collect();
    if names.is_empty() {
        report.info("Slides and documents as pictures: no office program found (install LibreOffice, or import a PDF or the text instead)");
    } else {
        report.ok(format!("Slides and documents as pictures: {}", names.join(", ")));
    }
}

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
