use std::path::{Path, PathBuf};
use std::time::Duration;

use protocol::model::Service;

use super::ServiceWriter;
use crate::settings::write_atomic;

#[cfg(not(test))]
const DELAYS: [Duration; 2] = [Duration::from_millis(250), Duration::from_secs(1)];
#[cfg(test)]
const DELAYS: [Duration; 2] = [Duration::from_millis(1), Duration::from_millis(1)];
const KEEP: usize = 20;

pub(super) fn save_with_retry<W: ServiceWriter>(writer: &W, service: &Service) -> anyhow::Result<()> {
    let mut result = writer.save(service);
    for delay in DELAYS {
        let Err(e) = &result else { break };
        log::warn!("Saving service {} failed ({e:#}); trying again", service.id);
        std::thread::sleep(delay);
        result = writer.save(service);
    }
    result
}

pub(super) fn keep_copy(dir: &Path, service: &Service, now_ms: i64) -> Option<PathBuf> {
    std::fs::create_dir_all(dir).ok()?;
    let path = dir.join(format!("{}-{now_ms}.json", service.id));
    write_atomic(&path, service).ok()?;
    let mut copies: Vec<PathBuf> = std::fs::read_dir(dir).ok()?.flatten().map(|entry| entry.path()).collect();
    copies.sort_by_key(|copy| std::cmp::Reverse(copy.metadata().and_then(|m| m.modified()).ok()));
    for old in copies.into_iter().skip(KEEP) {
        let _ = std::fs::remove_file(old);
    }
    Some(path)
}
