use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const WATCH_DEPTH: usize = 2;
const WATCH_LIMIT: usize = 500;
const SEEN_LIMIT: usize = 20_000;
const QUIET: Duration = Duration::from_secs(10);
const LEDGER: &str = "watched-files.json";

#[derive(Clone)]
pub struct Seen {
    path: PathBuf,
    keys: BTreeSet<String>,
}

impl Seen {
    pub fn load(data_dir: &Path) -> Self {
        let path = data_dir.join(LEDGER);
        let keys = std::fs::read(&path).ok().and_then(|bytes| serde_json::from_slice::<BTreeSet<String>>(&bytes).ok()).unwrap_or_default();
        Self { path, keys }
    }

    pub fn contains(&self, key: &str) -> bool {
        self.keys.contains(key)
    }

    pub fn insert(&mut self, key: String) {
        self.keys.insert(key);
        while self.keys.len() > SEEN_LIMIT {
            let Some(first) = self.keys.iter().next().cloned() else { break };
            self.keys.remove(&first);
        }
    }

    pub fn save(&self) -> std::io::Result<()> {
        let partial = self.path.with_extension("json.partial");
        std::fs::write(&partial, serde_json::to_vec(&self.keys)?)?;
        std::fs::rename(&partial, &self.path)
    }
}

pub fn file_key(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?.duration_since(SystemTime::UNIX_EPOCH).ok()?.as_secs();
    Some(format!("{}|{}|{modified}", path.to_string_lossy().to_lowercase(), meta.len()))
}

pub fn pending_files(folder: &Path, seen: &Seen, is_media: impl Fn(&Path) -> bool) -> Vec<(PathBuf, String)> {
    let mut found = Vec::new();
    collect(folder, WATCH_DEPTH, &is_media, &mut found);
    let now = SystemTime::now();
    let mut pending: Vec<(PathBuf, String)> = found
        .into_iter()
        .filter(|path| settled(path, now))
        .filter_map(|path| file_key(&path).map(|key| (path, key)))
        .filter(|(_, key)| !seen.contains(key))
        .collect();
    pending.sort();
    pending.truncate(WATCH_LIMIT);
    pending
}

fn settled(path: &Path, now: SystemTime) -> bool {
    std::fs::metadata(path).and_then(|m| m.modified()).is_ok_and(|modified| now.duration_since(modified).is_ok_and(|age| age >= QUIET))
}

fn collect(folder: &Path, depth: usize, is_media: &impl Fn(&Path) -> bool, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let hidden = path.file_name().and_then(|n| n.to_str()).is_none_or(|n| n.starts_with('.') || n.starts_with('~'));
        if hidden {
            continue;
        }
        match entry.file_type() {
            Ok(kind) if kind.is_dir() && depth > 0 => collect(&path, depth - 1, is_media, found),
            Ok(kind) if kind.is_file() && is_media(&path) => found.push(path),
            _ => {}
        }
    }
}

pub fn clean_folders(folders: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for folder in folders.into_iter().map(|f| f.trim().to_string()).filter(|f| !f.is_empty()) {
        if !out.contains(&folder) {
            out.push(folder);
        }
    }
    out
}

#[cfg(test)]
mod tests;
