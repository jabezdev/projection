use std::path::Path;

use tauri::Manager;

use super::{Finding, Level};
use crate::settings::ConfigStore;
use crate::system::{budget, crash, gpu_ladder};

fn finding(level: Level, area: &str, text: impl Into<String>, next: &str) -> Finding {
    Finding { level, area: area.into(), text: text.into(), next: Some(next.into()), item_id: None }
}

pub fn computer(app: &tauri::AppHandle, data_dir: &Path) -> (Vec<Finding>, Vec<String>) {
    let report = crate::system::check::quick(app, data_dir);
    let mut problems = Vec::new();
    let mut passed = Vec::new();
    for (area, level, text) in report.lines() {
        match level {
            Level::Warn | Level::Fail => problems.push(Finding { level, area: area.into(), text: text.into(), next: None, item_id: None }),
            Level::Ok => passed.push(text.into()),
            Level::Info => {}
        }
    }
    (problems, passed)
}

pub fn app_state(app: &tauri::AppHandle) -> (Vec<Finding>, Vec<String>) {
    let mut problems = Vec::new();
    let mut passed = Vec::new();
    if let Some(ladder) = app.try_state::<std::sync::Arc<gpu_ladder::Ladder>>() {
        let rung = ladder.rung();
        if rung == render_engine::GpuMode::Automatic {
            passed.push("The screens use the normal graphics".into());
        } else {
            problems.push(finding(Level::Warn, "Screens", format!("The screens run with {}", gpu_ladder::label(rung)), "Update the graphics driver, then use Try automatic graphics again in Settings, System."));
        }
    }
    let status = budget::current();
    if status.slow {
        problems.push(finding(Level::Warn, "Screens", format!("The screens are slow: {}", status.detail), "Use a still background or turn off glow and shadow in Settings, Projection."));
    }
    if crash::pending(&crate::system::logging::logs_dir()).is_some() {
        problems.push(finding(Level::Warn, "PALTO", "A crash report from last time has not been dealt with", "Settings, System, Crash reports."));
    }
    if let Some(sync) = app.try_state::<crate::sync::SyncHandle>() {
        let conflicts = sync.conflicts();
        if conflicts > 0 {
            problems.push(finding(Level::Warn, "Cloud sync", format!("{conflicts} changes clash with the online copy"), "Settings, Cloud sync, Review."));
        }
    }
    if app.state::<ConfigStore>().get().crash_reports == crash::NEVER {
        passed.push("Crash reports are switched off".into());
    }
    (problems, passed)
}
