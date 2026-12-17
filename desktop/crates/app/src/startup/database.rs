use std::path::{Path, PathBuf};

use persistence::Repository;

use super::StartupNotice;
use crate::settings::DB_FILENAME;
use crate::system::backup;

fn open_sound(path: &Path) -> anyhow::Result<Repository> {
    let repo = Repository::new(path)?;
    anyhow::ensure!(repo.is_sound(), "the database failed its integrity check");
    Ok(repo)
}

fn set_aside(path: &Path, stamp: i64) -> PathBuf {
    let aside = path.with_file_name(format!("app.damaged-{stamp}.db"));
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let from = PathBuf::from(format!("{}{suffix}", path.display()));
        if from.exists() {
            let to = PathBuf::from(format!("{}{suffix}", aside.display()));
            if let Err(e) = std::fs::rename(&from, &to) {
                log::error!("Setting aside {}: {e}", from.display());
            }
        }
    }
    aside
}

pub(super) fn open(dir: &Path, now_ms: i64) -> anyhow::Result<(Repository, Option<StartupNotice>)> {
    let path = dir.join(DB_FILENAME);
    let problem = match open_sound(&path) {
        Ok(repo) => return Ok((repo, None)),
        Err(e) => format!("{e:#}"),
    };
    log::error!("The library at {} cannot be used ({problem})", path.display());
    let aside = set_aside(&path, now_ms);
    let restored = match backup::restore_latest(dir, &path) {
        Ok(Some(at)) => open_sound(&path).ok().map(|repo| (repo, at)),
        Ok(None) => None,
        Err(e) => {
            log::error!("Restoring a backup: {e:#}");
            None
        }
    };
    match restored {
        Some((repo, at)) => {
            let when = chrono::DateTime::<chrono::Local>::from(at).format("%d %b %Y, %H:%M");
            Ok((repo, Some(StartupNotice::new(
                "Your library was restored from a backup",
                format!("The library file was damaged ({problem}). PALTO restored the automatic backup from {when}, so songs and services changed since then are missing. The damaged file was kept as {}.", aside.display()),
                "Check your songs and the next service before you start. The damaged file can be sent to whoever supports PALTO.",
            ))))
        }
        None => {
            let _ = std::fs::remove_file(&path);
            Ok((Repository::new(&path)?, Some(StartupNotice::new(
                "Your library could not be opened",
                format!("The library file was damaged ({problem}) and there is no backup to restore, so PALTO started with an empty library. The damaged file was kept as {}.", aside.display()),
                "Send the damaged file to whoever supports PALTO, or sync from the online library in Settings, Cloud sync.",
            ))))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("magi-db-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_healthy_library_opens_without_a_notice() {
        let dir = temp_dir();
        let (_, notice) = open(&dir, 1).unwrap();
        assert!(notice.is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_damaged_library_is_set_aside_and_replaced_by_the_backup() {
        let dir = temp_dir();
        let repo = Repository::new(dir.join(DB_FILENAME)).unwrap();
        repo.save_service(&protocol::model::Service { id: "s".into(), scheduled_at_ms: 1, title: "Sunday".into(), leader: None, notes: None, ended_at_ms: None, items: Vec::new() }, 2).unwrap();
        backup::automatic_if_due(&repo, &dir, "", std::time::SystemTime::now()).unwrap().unwrap();
        drop(repo);
        std::fs::write(dir.join(DB_FILENAME), vec![9u8; 8192]).unwrap();

        let (repo, notice) = open(&dir, 77).unwrap();
        assert_eq!(repo.list_services().unwrap()[0].title, "Sunday");
        assert_eq!(notice.unwrap().title, "Your library was restored from a backup");
        assert!(dir.join("app.damaged-77.db").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_damaged_library_without_a_backup_starts_empty_and_keeps_the_old_file() {
        let dir = temp_dir();
        std::fs::write(dir.join(DB_FILENAME), vec![9u8; 8192]).unwrap();
        let (repo, notice) = open(&dir, 5).unwrap();
        assert!(repo.list_services().unwrap().is_empty());
        assert_eq!(notice.unwrap().title, "Your library could not be opened");
        assert!(dir.join("app.damaged-5.db").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
