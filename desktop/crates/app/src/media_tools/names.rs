use std::path::{Path, PathBuf};

pub fn unique_copy(folder: &Path, source: &Path, suffix: &str, extension: &str) -> PathBuf {
    let stem = source.file_stem().and_then(|s| s.to_str()).unwrap_or("media");
    for attempt in 1.. {
        let label = if attempt == 1 { suffix.to_string() } else { format!("{suffix} {attempt}") };
        let candidate = folder.join(format!("{stem} ({label}).{extension}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    unreachable!("the loop returns")
}

pub fn partial_of(target: &Path) -> PathBuf {
    let extension = target.extension().and_then(|e| e.to_str()).unwrap_or("tmp");
    target.with_extension(format!("partial.{extension}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_get_a_suffix_and_never_overwrite() {
        let dir = std::env::temp_dir().join(format!("palto-names-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("Welcome.mov");
        let first = unique_copy(&dir, &source, "lighter", "mp4");
        assert_eq!(first.file_name().unwrap(), "Welcome (lighter).mp4");
        std::fs::write(&first, b"x").unwrap();
        assert_eq!(unique_copy(&dir, &source, "lighter", "mp4").file_name().unwrap(), "Welcome (lighter 2).mp4");
        assert_eq!(partial_of(&first).file_name().unwrap(), "Welcome (lighter).partial.mp4");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
