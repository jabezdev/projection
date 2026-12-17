use std::path::{Path, PathBuf};

use super::report::Report;
use crate::settings::write_atomic;

const KEEP: usize = 5;
const FOLDER: &str = "crashes";

pub fn folder(logs: &Path) -> PathBuf {
    logs.join(FOLDER)
}

pub fn save(logs: &Path, report: &Report) -> anyhow::Result<()> {
    let dir = folder(logs);
    std::fs::create_dir_all(&dir)?;
    write_atomic(&dir.join(format!("{}.json", report.id)), report)?;
    prune(&dir);
    Ok(())
}

pub fn all(logs: &Path) -> Vec<Report> {
    let mut reports: Vec<Report> = std::fs::read_dir(folder(logs)).into_iter().flatten().flatten()
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "json"))
        .filter_map(|entry| serde_json::from_slice(&std::fs::read(entry.path()).ok()?).ok())
        .collect();
    reports.sort_by_key(|report| std::cmp::Reverse(report.created_ms));
    reports
}

pub fn pending(logs: &Path) -> Option<Report> {
    all(logs).into_iter().find(|report| !report.handled)
}

pub fn mark_handled(logs: &Path, id: &str) -> anyhow::Result<()> {
    let Some(mut report) = all(logs).into_iter().find(|report| report.id == id) else { return Ok(()) };
    report.handled = true;
    save(logs, &report)
}

pub fn handle_all(logs: &Path) {
    for report in all(logs).into_iter().filter(|report| !report.handled) {
        let _ = mark_handled(logs, &report.id);
    }
}

fn prune(dir: &Path) {
    let mut files: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
    files.sort();
    let excess = files.len().saturating_sub(KEEP);
    for old in files.into_iter().take(excess) {
        let _ = std::fs::remove_file(old);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("magi-crash-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_newest_unhandled_report_is_the_pending_one() {
        let dir = temp_dir();
        save(&dir, &Report::unexpected_exit(1_000, "automatic")).unwrap();
        save(&dir, &Report::unexpected_exit(2_000, "automatic")).unwrap();
        assert_eq!(pending(&dir).unwrap().id, "crash-2000");
        mark_handled(&dir, "crash-2000").unwrap();
        assert_eq!(pending(&dir).unwrap().id, "crash-1000");
        handle_all(&dir);
        assert!(pending(&dir).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_the_last_few_reports_are_kept() {
        let dir = temp_dir();
        for at in 1..=8 {
            save(&dir, &Report::unexpected_exit(at * 1_000, "automatic")).unwrap();
        }
        let kept = all(&dir);
        assert_eq!(kept.len(), KEEP);
        assert_eq!(kept[0].id, "crash-8000");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
