use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

pub const MAX_JSON: u64 = 32 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 20_000;

pub fn safe_entry(name: &str) -> bool {
    !name.is_empty() && !name.starts_with(['/', '\\']) && !name.contains('\\') && !name.contains(':') && name.split('/').all(|part| part != ".." && part != ".")
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut hasher = Sha256::new();
    let mut file = std::fs::File::open(path)?;
    let mut buffer = vec![0u8; 256 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            return Ok(hex(&hasher.finalize()));
        }
        hasher.update(&buffer[..read]);
    }
}

pub fn read_json<T: DeserializeOwned, R: Read + Seek>(archive: &mut zip::ZipArchive<R>, name: &str) -> anyhow::Result<T> {
    let entry = archive.by_name(name).map_err(|_| anyhow::anyhow!("the file has no {name}"))?;
    anyhow::ensure!(entry.size() <= MAX_JSON, "{name} is too large");
    let mut bytes = Vec::new();
    entry.take(MAX_JSON).read_to_end(&mut bytes)?;
    serde_json::from_slice(&bytes).map_err(|e| anyhow::anyhow!("{name} is damaged: {e}"))
}

pub fn names_under<R: Read + Seek>(archive: &mut zip::ZipArchive<R>, folder: &str) -> Vec<String> {
    let mut names: Vec<String> = (0..archive.len().min(MAX_ENTRIES)).filter_map(|i| archive.by_index(i).ok().map(|e| e.name().map(|n| n.into_owned()).unwrap_or_default())).filter(|n| n.starts_with(folder) && n.ends_with(".json") && safe_entry(n)).collect();
    names.sort();
    names
}

pub fn add_json<W: Write + Seek>(zip: &mut zip::ZipWriter<W>, name: &str, value: &impl serde::Serialize) -> anyhow::Result<()> {
    zip.start_file(name, zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated))?;
    zip.write_all(&serde_json::to_vec_pretty(value)?)?;
    Ok(())
}

pub fn add_file<W: Write + Seek>(zip: &mut zip::ZipWriter<W>, name: &str, path: &Path) -> anyhow::Result<(u64, String)> {
    zip.start_file(name, zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored).large_file(true))?;
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 256 * 1024];
    let mut total = 0;
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            return Ok((total, hex(&hasher.finalize())));
        }
        hasher.update(&buffer[..read]);
        zip.write_all(&buffer[..read])?;
        total += read as u64;
    }
}

pub fn store_entry<R: Read + Seek>(archive: &mut zip::ZipArchive<R>, entry: &str, folder: &Path, hint: &str) -> anyhow::Result<(PathBuf, String)> {
    anyhow::ensure!(safe_entry(entry), "the file has an unsafe name: {entry}");
    std::fs::create_dir_all(folder)?;
    let mut source = archive.by_name(entry).map_err(|_| anyhow::anyhow!("the file is missing {entry}"))?;
    let partial = folder.join(format!(".import-{}.partial", protocol::model::new_id()));
    let outcome = (|| -> anyhow::Result<String> {
        let mut out = std::fs::File::create(&partial)?;
        let mut hasher = Sha256::new();
        let mut buffer = vec![0u8; 256 * 1024];
        loop {
            let read = source.read(&mut buffer)?;
            if read == 0 {
                out.flush()?;
                return Ok(hex(&hasher.finalize()));
            }
            hasher.update(&buffer[..read]);
            out.write_all(&buffer[..read])?;
        }
    })();
    let sha = match outcome {
        Ok(sha) => sha,
        Err(e) => {
            let _ = std::fs::remove_file(&partial);
            return Err(e);
        }
    };
    let name = crate::export::safe_name(crate::text::file_stem(hint).as_str());
    let extension = Some(crate::text::extension(hint)).filter(|e| e.len() <= 8 && e.chars().all(|c| c.is_ascii_alphanumeric())).unwrap_or_default();
    for attempt in 1.. {
        let file = match (attempt, extension.is_empty()) {
            (1, true) => name.clone(),
            (1, false) => format!("{name}.{extension}"),
            (n, true) => format!("{name} ({n})"),
            (n, false) => format!("{name} ({n}).{extension}"),
        };
        let target = folder.join(file);
        if target.exists() {
            if sha256_file(&target).is_ok_and(|existing| existing == sha) {
                let _ = std::fs::remove_file(&partial);
                return Ok((target, sha));
            }
            continue;
        }
        std::fs::rename(&partial, &target).inspect_err(|_| {
            let _ = std::fs::remove_file(&partial);
        })?;
        return Ok((target, sha));
    }
    unreachable!("the loop returns")
}

#[cfg(test)]
pub fn temp_folder() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("interchange-{}", protocol::model::new_id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsafe_entry_names_are_refused() {
        for bad in ["../x", "a/../b", "/abs", "C:evil", "a\\b", ""] {
            assert!(!safe_entry(bad), "{bad}");
        }
        assert!(safe_entry("media/1-photo.png"));
    }

    #[test]
    fn a_stored_entry_is_deduplicated_by_content() {
        let mut buffer = std::io::Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut buffer);
            zip.start_file("media/a.png", zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(b"pixels").unwrap();
            zip.finish().unwrap();
        }
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(buffer.into_inner())).unwrap();
        let folder = temp_folder();
        let (first, sha) = store_entry(&mut archive, "media/a.png", &folder, "Photo.png").unwrap();
        let (second, again) = store_entry(&mut archive, "media/a.png", &folder, "Photo.png").unwrap();
        assert_eq!((first.clone(), sha), (second, again));
        std::fs::write(&first, b"changed").unwrap();
        let (third, _) = store_entry(&mut archive, "media/a.png", &folder, "Photo.png").unwrap();
        assert_eq!(third.file_name().unwrap(), "Photo (2).png");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2);
        assert!(store_entry(&mut archive, "../x", &folder, "x").is_err());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
