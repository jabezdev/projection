use super::*;

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("palto-watch-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn media(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "png" || e == "mp4")
}

fn write_old(path: &Path, bytes: &[u8]) {
    std::fs::write(path, bytes).unwrap();
    let file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
    file.set_modified(SystemTime::now() - Duration::from_secs(3600)).unwrap();
}

fn names(pending: &[(PathBuf, String)]) -> Vec<String> {
    pending.iter().map(|(p, _)| p.file_name().unwrap().to_string_lossy().into_owned()).collect()
}

#[test]
fn new_media_is_found_two_folders_deep_and_other_files_are_skipped() {
    let root = Temp::new();
    let watched = root.path().join("weekly");
    std::fs::create_dir_all(watched.join("series").join("deep").join("deeper")).unwrap();
    write_old(&watched.join("notice.png"), b"new");
    write_old(&watched.join("notes.txt"), b"skip");
    write_old(&watched.join(".hidden.png"), b"skip");
    write_old(&watched.join("series").join("part1.mp4"), b"video");
    write_old(&watched.join("series").join("deep").join("deeper").join("too-far.png"), b"x");
    let seen = Seen::load(root.path());
    assert_eq!(names(&pending_files(&watched, &seen, media)), ["notice.png", "part1.mp4"]);
}

#[test]
fn a_file_is_taken_once_even_if_the_library_copy_is_deleted() {
    let root = Temp::new();
    let watched = root.path().join("weekly");
    std::fs::create_dir_all(&watched).unwrap();
    write_old(&watched.join("notice.png"), b"new");
    let mut seen = Seen::load(root.path());
    let pending = pending_files(&watched, &seen, media);
    assert_eq!(pending.len(), 1);
    seen.insert(pending[0].1.clone());
    seen.save().unwrap();
    let reloaded = Seen::load(root.path());
    assert!(pending_files(&watched, &reloaded, media).is_empty());
    write_old(&watched.join("notice.png"), b"edited and longer");
    assert_eq!(pending_files(&watched, &reloaded, media).len(), 1, "an edited file is new again");
}

#[test]
fn files_still_being_copied_wait_for_the_next_check() {
    let root = Temp::new();
    std::fs::write(root.path().join("busy.mp4"), b"half").unwrap();
    assert!(pending_files(root.path(), &Seen::load(root.path()), media).is_empty());
}

#[test]
fn a_missing_folder_finds_nothing() {
    let root = Temp::new();
    assert!(pending_files(&root.path().join("gone"), &Seen::load(root.path()), media).is_empty());
}

#[test]
fn folders_are_trimmed_and_deduplicated() {
    assert_eq!(clean_folders(vec![" D:\\Notices ".into(), "".into(), "D:\\Notices".into(), "E:\\Videos".into()]), ["D:\\Notices", "E:\\Videos"]);
}
