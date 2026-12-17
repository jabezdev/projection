use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const POINTER: &str = "data-location.json";
pub const PORTABLE_MARKER: &str = "portable.txt";
pub const PORTABLE_FOLDER: &str = "PALTO-data";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Environment,
    Portable,
    Chosen,
    Default,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    pub dir: PathBuf,
    pub source: Source,
    pub warning: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Pointer {
    path: String,
}

pub fn resolve(default_dir: &Path, exe_dir: Option<&Path>, environment: Option<PathBuf>) -> Location {
    if let Some(dir) = environment.filter(|d| !d.as_os_str().is_empty()) {
        return Location { dir, source: Source::Environment, warning: None };
    }
    if let Some(exe) = exe_dir.filter(|e| e.join(PORTABLE_MARKER).is_file()) {
        return Location { dir: exe.join(PORTABLE_FOLDER), source: Source::Portable, warning: None };
    }
    if let Ok(bytes) = std::fs::read(default_dir.join(POINTER)) {
        if let Ok(pointer) = serde_json::from_slice::<Pointer>(&bytes) {
            let chosen = PathBuf::from(&pointer.path);
            if chosen.join("app.db").is_file() || chosen.is_dir() && std::fs::read_dir(&chosen).is_ok_and(|mut d| d.next().is_none()) {
                return Location { dir: chosen, source: Source::Chosen, warning: None };
            }
            return Location { dir: default_dir.to_path_buf(), source: Source::Default, warning: Some(format!("The data folder {} was not found (is the drive or network folder connected?). PALTO started with its default folder instead, so the services and songs you made in {} are not shown.", pointer.path, pointer.path)) };
        }
    }
    Location { dir: default_dir.to_path_buf(), source: Source::Default, warning: None }
}

pub fn write_pointer(default_dir: &Path, chosen: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(default_dir)?;
    if chosen == default_dir {
        let _ = std::fs::remove_file(default_dir.join(POINTER));
        return Ok(());
    }
    let temporary = default_dir.join(format!("{POINTER}.partial"));
    std::fs::write(&temporary, serde_json::to_vec_pretty(&Pointer { path: chosen.to_string_lossy().into_owned() })?)?;
    std::fs::rename(&temporary, default_dir.join(POINTER))?;
    Ok(())
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Moved {
    pub files: usize,
    pub bytes: u64,
}

const SKIPPED: [&str; 5] = ["app.db", "app.db-journal", "app.db-wal", "app.db-shm", crate::restore::PENDING];

fn copy_tree(from: &Path, to: &Path, top: bool, moved: &mut Moved) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_text = name.to_string_lossy();
        if (top && (SKIPPED.contains(&name_text.as_ref()) || name_text == POINTER)) || name_text.ends_with(".partial") {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_tree(&entry.path(), &to.join(&name), false, moved)?;
        } else if kind.is_file() {
            moved.bytes += std::fs::copy(entry.path(), to.join(&name))?;
            moved.files += 1;
        }
    }
    Ok(())
}

pub fn check_target(from: &Path, to: &Path) -> anyhow::Result<()> {
    anyhow::ensure!(to.is_absolute(), "choose a full folder path");
    anyhow::ensure!(to != from, "that is already the data folder");
    anyhow::ensure!(!to.starts_with(from) && !from.starts_with(to), "choose a folder outside the current data folder, and not one that contains it");
    if to.exists() {
        anyhow::ensure!(to.is_dir() && std::fs::read_dir(to)?.next().is_none(), "choose an empty folder (or a new one): PALTO will not mix its files with other files");
    }
    Ok(())
}

pub fn move_data(from: &Path, to: &Path, copy_database: impl FnOnce(&Path) -> anyhow::Result<()>) -> anyhow::Result<Moved> {
    check_target(from, to)?;
    let existed = to.exists();
    std::fs::create_dir_all(to)?;
    let outcome = (|| {
        let probe = to.join(".palto-write-test");
        std::fs::write(&probe, b"x").map_err(|e| anyhow::anyhow!("PALTO cannot write to that folder: {e}"))?;
        std::fs::remove_file(&probe)?;
        let mut moved = Moved::default();
        copy_tree(from, to, true, &mut moved)?;
        copy_database(&to.join("app.db"))?;
        crate::relocate::rewrite_folder(to, &from.to_string_lossy(), &to.to_string_lossy())?;
        Ok(moved)
    })();
    if outcome.is_err() {
        if existed {
            for entry in std::fs::read_dir(to).into_iter().flatten().flatten() {
                let _ = std::fs::remove_dir_all(entry.path()).or_else(|_| std::fs::remove_file(entry.path()));
            }
        } else {
            let _ = std::fs::remove_dir_all(to);
        }
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::temp_folder;

    #[test]
    fn the_environment_beats_portable_beats_a_chosen_folder() {
        let default = temp_folder();
        let exe = temp_folder();
        let chosen = temp_folder();
        write_pointer(&default, &chosen).unwrap();
        assert_eq!(resolve(&default, Some(&exe), None).source, Source::Chosen);
        std::fs::write(exe.join(PORTABLE_MARKER), b"").unwrap();
        let portable = resolve(&default, Some(&exe), None);
        assert_eq!((portable.source, portable.dir), (Source::Portable, exe.join(PORTABLE_FOLDER)));
        assert_eq!(resolve(&default, Some(&exe), Some("/env".into())).source, Source::Environment);
        for dir in [default, exe, chosen] {
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn a_chosen_folder_that_is_gone_falls_back_with_a_warning() {
        let default = temp_folder();
        write_pointer(&default, Path::new("/gone/palto")).unwrap();
        let location = resolve(&default, None, None);
        assert_eq!(location.source, Source::Default);
        assert!(location.warning.unwrap().contains("/gone/palto"));
        write_pointer(&default, &default).unwrap();
        assert!(resolve(&default, None, None).warning.is_none());
        std::fs::remove_dir_all(default).unwrap();
    }

    #[test]
    fn moving_copies_everything_and_repoints_media() {
        let from = temp_folder();
        let to = temp_folder();
        std::fs::remove_dir_all(&to).unwrap();
        std::fs::create_dir_all(from.join("media")).unwrap();
        std::fs::write(from.join("media/a.png"), b"png").unwrap();
        std::fs::write(from.join("app-config.json"), br#"{"x":1}"#).unwrap();
        std::fs::write(from.join("output-settings.json"), format!(r#"{{"logoPath":"{}/media/a.png"}}"#, from.to_string_lossy())).unwrap();
        let from_text = from.to_string_lossy().into_owned();
        let moved = move_data(&from, &to, |db| {
            std::fs::write(db, b"")?;
            std::fs::remove_file(db)?;
            let connection = rusqlite::Connection::open(db)?;
            connection.execute_batch(&format!("CREATE TABLE media_path (media_id TEXT PRIMARY KEY, path TEXT NOT NULL); INSERT INTO media_path VALUES ('m', '{from_text}/media/a.png');"))?;
            Ok(())
        })
        .unwrap();
        assert_eq!(moved.files, 3);
        assert_eq!(std::fs::read(to.join("media/a.png")).unwrap(), b"png");
        let connection = rusqlite::Connection::open(to.join("app.db")).unwrap();
        let path: String = connection.query_row("SELECT path FROM media_path", [], |r| r.get(0)).unwrap();
        assert_eq!(path, format!("{}/media/a.png", to.to_string_lossy()));
        assert!(std::fs::read_to_string(to.join("output-settings.json")).unwrap().contains(&*to.to_string_lossy()));
        assert!(from.join("media/a.png").exists(), "the old folder is left alone");
        std::fs::remove_dir_all(from).unwrap();
        std::fs::remove_dir_all(to).unwrap();
    }

    #[test]
    fn unsuitable_targets_are_refused() {
        let from = temp_folder();
        let busy = temp_folder();
        std::fs::write(busy.join("x.txt"), b"x").unwrap();
        assert!(check_target(&from, &busy).is_err());
        assert!(check_target(&from, &from.join("inside")).is_err());
        assert!(check_target(&from, &from).is_err());
        assert!(check_target(&from, Path::new("relative")).is_err());
        std::fs::remove_dir_all(from).unwrap();
        std::fs::remove_dir_all(busy).unwrap();
    }
}
