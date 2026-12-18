use std::path::{Path, PathBuf};

const WATCH_DEPTH: usize = 2;
pub const WATCH_LIMIT: usize = 500;

pub fn pending_files(folder: &Path, media_folder: &Path, is_media: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut found = Vec::new();
    collect(folder, WATCH_DEPTH, &is_media, &mut found);
    found.retain(|path| !already_copied(path, media_folder));
    found.sort();
    found.truncate(WATCH_LIMIT);
    found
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

fn already_copied(path: &Path, media_folder: &Path) -> bool {
    let Some(name) = path.file_name() else { return true };
    let size = |p: &Path| std::fs::metadata(p).map(|m| m.len()).ok();
    let copy = media_folder.join(name);
    copy.exists() && size(&copy) == size(path)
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
mod tests {
    use super::*;

    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!("palto-watch-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        fn path(&self) -> &Path { &self.0 }
    }
    impl Drop for Temp {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }

    fn media(path: &Path) -> bool {
        path.extension().is_some_and(|e| e == "png" || e == "mp4")
    }

    #[test]
    fn new_media_files_are_found_and_copies_already_in_the_library_are_skipped() {
        let root = Temp::new();
        let watched = root.path().join("weekly");
        let library = root.path().join("media");
        std::fs::create_dir_all(watched.join("series").join("deep").join("deeper")).unwrap();
        std::fs::create_dir_all(&library).unwrap();
        std::fs::write(watched.join("notice.png"), b"new").unwrap();
        std::fs::write(watched.join("old.png"), b"same").unwrap();
        std::fs::write(library.join("old.png"), b"same").unwrap();
        std::fs::write(watched.join("changed.png"), b"longer now").unwrap();
        std::fs::write(library.join("changed.png"), b"short").unwrap();
        std::fs::write(watched.join("notes.txt"), b"skip").unwrap();
        std::fs::write(watched.join(".hidden.png"), b"skip").unwrap();
        std::fs::write(watched.join("series").join("part1.mp4"), b"video").unwrap();
        std::fs::write(watched.join("series").join("deep").join("deeper").join("too-far.png"), b"x").unwrap();
        let names: Vec<String> = pending_files(&watched, &library, media).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
        assert_eq!(names, ["changed.png", "notice.png", "part1.mp4"]);
    }

    #[test]
    fn a_missing_folder_finds_nothing() {
        let root = Temp::new();
        assert!(pending_files(&root.path().join("gone"), root.path(), media).is_empty());
    }

    #[test]
    fn folders_are_trimmed_and_deduplicated() {
        assert_eq!(clean_folders(vec![" D:\\Notices ".into(), "".into(), "D:\\Notices".into(), "E:\\Videos".into()]), ["D:\\Notices", "E:\\Videos"]);
    }
}
