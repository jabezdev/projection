use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::archive::{safe_entry, MAX_JSON};

pub const SETTINGS_FILES: [&str; 4] = ["app-config.json", "output-settings.json", "output-displays.json", "input-bindings.json"];
pub const PENDING: &str = "restore-pending";
const MARKER: &str = "restore.json";
const DATABASE: &str = "app.db";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Staged {
    pub created: String,
    pub version: String,
    pub missing_media: u64,
    pub source_dir: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Applied {
    pub created: String,
    pub snapshot: PathBuf,
}

fn manifest(archive: &mut zip::ZipArchive<std::fs::File>) -> anyhow::Result<serde_json::Value> {
    let entry = archive.by_name("manifest.json").map_err(|_| anyhow::anyhow!("this is not a PALTO backup (it has no manifest)"))?;
    let mut bytes = Vec::new();
    entry.take(MAX_JSON).read_to_end(&mut bytes)?;
    let value: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| anyhow::anyhow!("this is not a PALTO backup (the manifest is damaged)"))?;
    anyhow::ensure!(value["app"] == "PALTO", "this is not a PALTO backup");
    Ok(value)
}

fn copy_entry(archive: &mut zip::ZipArchive<std::fs::File>, name: &str, to: &Path) -> anyhow::Result<()> {
    anyhow::ensure!(safe_entry(name), "the backup has an unsafe file name");
    let mut entry = archive.by_name(name).map_err(|_| anyhow::anyhow!("the backup has no {name}"))?;
    let mut out = std::fs::File::create(to)?;
    std::io::copy(&mut entry, &mut out)?;
    out.flush()?;
    Ok(())
}

fn check_database(path: &Path, newest_schema: i64) -> anyhow::Result<()> {
    let connection = rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|_| anyhow::anyhow!("the library inside the backup cannot be opened"))?;
    let verdict: String = connection.query_row("PRAGMA integrity_check", [], |r| r.get(0)).map_err(|_| anyhow::anyhow!("the library inside the backup is damaged"))?;
    anyhow::ensure!(verdict == "ok", "the library inside the backup is damaged ({verdict})");
    let version: Option<i64> = connection.query_row("SELECT MAX(version) FROM schema_migrations", [], |r| r.get(0)).map_err(|_| anyhow::anyhow!("the library inside the backup is not a PALTO library"))?;
    let version = version.unwrap_or(0);
    anyhow::ensure!(version <= newest_schema, "the backup was made by a newer PALTO (library version {version}). Update PALTO first.");
    connection.query_row("SELECT COUNT(*) FROM song", [], |r| r.get::<_, i64>(0)).map_err(|_| anyhow::anyhow!("the library inside the backup is not a PALTO library"))?;
    Ok(())
}

pub fn stage(zip_path: &Path, data_dir: &Path, newest_schema: i64) -> anyhow::Result<Staged> {
    let mut archive = zip::ZipArchive::new(std::fs::File::open(zip_path)?).map_err(|_| anyhow::anyhow!("this is not a PALTO backup (it is not a zip file)"))?;
    let manifest = manifest(&mut archive)?;
    let pending = data_dir.join(PENDING);
    let _ = std::fs::remove_dir_all(&pending);
    std::fs::create_dir_all(&pending)?;
    let result = (|| {
        copy_entry(&mut archive, DATABASE, &pending.join(DATABASE))?;
        check_database(&pending.join(DATABASE), newest_schema)?;
        for name in SETTINGS_FILES {
            if archive.by_name(name).is_ok() {
                copy_entry(&mut archive, name, &pending.join(name))?;
                serde_json::from_slice::<serde_json::Value>(&std::fs::read(pending.join(name))?).map_err(|_| anyhow::anyhow!("{name} in the backup is damaged"))?;
            }
        }
        let staged = Staged {
            created: manifest["created"].as_str().unwrap_or("an unknown time").to_string(),
            version: manifest["version"].as_str().unwrap_or("").to_string(),
            missing_media: manifest["missing_media"].as_u64().unwrap_or(0),
            source_dir: manifest["data_dir"].as_str().map(str::to_string),
        };
        std::fs::write(pending.join(MARKER), serde_json::to_vec(&staged)?)?;
        Ok(staged)
    })();
    if result.is_err() {
        let _ = std::fs::remove_dir_all(&pending);
    }
    result
}

pub fn is_staged(data_dir: &Path) -> bool {
    data_dir.join(PENDING).join(MARKER).is_file()
}

pub fn cancel(data_dir: &Path) {
    let _ = std::fs::remove_dir_all(data_dir.join(PENDING));
}

fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::rename(from, to).or_else(|_| std::fs::copy(from, to).and_then(|_| std::fs::remove_file(from)))
}

pub fn apply_pending(data_dir: &Path, now: u64) -> anyhow::Result<Option<Applied>> {
    let pending = data_dir.join(PENDING);
    let Ok(marker) = std::fs::read(pending.join(MARKER)) else { return Ok(None) };
    let outcome = (|| {
        let staged: Staged = serde_json::from_slice(&marker)?;
        let snapshot = data_dir.join("backups").join(format!("before-restore-{now}"));
        std::fs::create_dir_all(&snapshot)?;
        for name in std::iter::once(DATABASE).chain(SETTINGS_FILES) {
            if data_dir.join(name).is_file() {
                std::fs::copy(data_dir.join(name), snapshot.join(name))?;
            }
        }
        move_file(&pending.join(DATABASE), &data_dir.join(DATABASE))?;
        for name in SETTINGS_FILES {
            if pending.join(name).is_file() {
                move_file(&pending.join(name), &data_dir.join(name))?;
            }
        }
        if let Some(source) = staged.source_dir.as_deref().filter(|s| !s.is_empty()) {
            let target = data_dir.to_string_lossy();
            if source != target {
                crate::relocate::rewrite_folder(data_dir, source, &target)?;
            }
        }
        Ok(Applied { created: staged.created, snapshot })
    })();
    let _ = std::fs::remove_dir_all(&pending);
    outcome.map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::temp_folder;

    fn backup(folder: &Path, schema: i64, manifest: &str) -> PathBuf {
        let db = crate::sqlite_util::temp_db(&format!("CREATE TABLE schema_migrations (version INTEGER); INSERT INTO schema_migrations VALUES ({schema}); CREATE TABLE song (id TEXT); CREATE TABLE media_path (media_id TEXT PRIMARY KEY, path TEXT NOT NULL); INSERT INTO media_path VALUES ('m', '/source/media/a.png');"));
        let path = folder.join("backup.zip");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file("app.db", options).unwrap();
        zip.write_all(&std::fs::read(&db).unwrap()).unwrap();
        zip.start_file("output-settings.json", options).unwrap();
        zip.write_all(br#"{"logoPath":"/source/logo.png"}"#).unwrap();
        zip.start_file("manifest.json", options).unwrap();
        zip.write_all(manifest.as_bytes()).unwrap();
        zip.finish().unwrap();
        std::fs::remove_file(db).unwrap();
        path
    }

    const GOOD: &str = r#"{"app":"PALTO","version":"0.5.0","created":"2026-12-01","missing_media":2,"data_dir":"/source"}"#;

    #[test]
    fn a_backup_is_checked_staged_and_applied_on_the_next_start() {
        let folder = temp_folder();
        let data = temp_folder();
        std::fs::write(data.join("app.db"), b"current library").unwrap();
        let staged = stage(&backup(&folder, 5, GOOD), &data, 5).unwrap();
        assert_eq!((staged.created.as_str(), staged.missing_media), ("2026-12-01", 2));
        assert!(is_staged(&data));
        assert_eq!(std::fs::read(data.join("app.db")).unwrap(), b"current library", "staging changes nothing yet");
        let applied = apply_pending(&data, 77).unwrap().unwrap();
        assert_eq!(std::fs::read(applied.snapshot.join("app.db")).unwrap(), b"current library");
        assert!(!data.join(PENDING).exists());
        let connection = rusqlite::Connection::open(data.join("app.db")).unwrap();
        let path: String = connection.query_row("SELECT path FROM media_path", [], |r| r.get(0)).unwrap();
        assert_eq!(path, format!("{}/media/a.png", data.to_string_lossy()));
        assert!(std::fs::read_to_string(data.join("output-settings.json")).unwrap().contains(&*data.to_string_lossy()));
        assert!(apply_pending(&data, 78).unwrap().is_none());
        std::fs::remove_dir_all(folder).unwrap();
        std::fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn bad_backups_are_refused_and_leave_nothing_behind() {
        let folder = temp_folder();
        let data = temp_folder();
        assert!(stage(&backup(&folder, 9, GOOD), &data, 5).unwrap_err().to_string().contains("newer PALTO"));
        assert!(stage(&backup(&folder, 5, r#"{"app":"Other"}"#), &data, 5).unwrap_err().to_string().contains("not a PALTO backup"));
        std::fs::write(folder.join("x.zip"), b"nope").unwrap();
        assert!(stage(&folder.join("x.zip"), &data, 5).is_err());
        assert!(!data.join(PENDING).exists());
        std::fs::remove_dir_all(folder).unwrap();
        std::fs::remove_dir_all(data).unwrap();
    }
}
