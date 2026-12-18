use std::path::{Path, PathBuf};

use serde::Serialize;

pub const FONT_FOLDER: &str = "fonts";
const LARGEST_FONT: u64 = 40 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct UploadedFont {
    pub file: String,
    pub families: Vec<String>,
}

pub fn folder(data_dir: &Path) -> PathBuf {
    data_dir.join(FONT_FOLDER)
}

pub fn add(data_dir: &Path, source: &Path) -> Result<(UploadedFont, Vec<u8>), String> {
    if !render_engine::is_font_file(source) {
        return Err("Choose a .ttf, .otf, .ttc or .otc font file.".into());
    }
    let size = std::fs::metadata(source).map_err(|e| format!("Reading {}: {e}", source.display()))?.len();
    if size > LARGEST_FONT {
        return Err("That font file is larger than 40 MB. Choose a smaller one.".into());
    }
    let bytes = std::fs::read(source).map_err(|e| format!("Reading {}: {e}", source.display()))?;
    let families = render_engine::font_families(&bytes);
    if families.is_empty() {
        return Err("That file is not a usable font. Choose a .ttf or .otf file.".into());
    }
    let name = source.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "font.ttf".into());
    let target = folder(data_dir).join(&name);
    std::fs::create_dir_all(folder(data_dir)).map_err(|e| format!("Creating the fonts folder: {e}"))?;
    std::fs::write(&target, &bytes).map_err(|e| format!("Saving {name}: {e}"))?;
    Ok((UploadedFont { file: name, families }, bytes))
}

pub fn list(data_dir: &Path) -> Vec<UploadedFont> {
    let Ok(entries) = std::fs::read_dir(folder(data_dir)) else { return Vec::new() };
    let mut fonts: Vec<UploadedFont> = entries
        .flatten()
        .filter(|e| render_engine::is_font_file(&e.path()))
        .filter_map(|e| {
            let families = render_engine::font_families(&std::fs::read(e.path()).ok()?);
            Some(UploadedFont { file: e.file_name().to_string_lossy().into_owned(), families })
        })
        .collect();
    fonts.sort_by(|a, b| a.file.to_lowercase().cmp(&b.file.to_lowercase()));
    fonts
}

fn uploaded_path(data_dir: &Path, file: &str) -> Result<PathBuf, String> {
    if file.contains(['/', '\\']) || file.contains("..") {
        return Err("That is not an uploaded font.".into());
    }
    Ok(folder(data_dir).join(file))
}

pub fn read(data_dir: &Path, file: &str) -> Result<Vec<u8>, String> {
    std::fs::read(uploaded_path(data_dir, file)?).map_err(|_| "That font is no longer in the fonts folder.".to_string())
}

pub fn remove(data_dir: &Path, file: &str) -> Result<Vec<String>, String> {
    let path = uploaded_path(data_dir, file)?;
    let families = render_engine::font_families(&std::fs::read(&path).map_err(|_| "That font is no longer in the fonts folder.".to_string())?);
    std::fs::remove_file(&path).map_err(|e| format!("Removing {file}: {e}"))?;
    Ok(families)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FONT: &[u8] = include_bytes!("../../../render_engine/assets/lucide/lucide.ttf");

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("palto-fonts-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_font_is_copied_listed_and_removed() {
        let (data, source) = (scratch("data"), scratch("source"));
        let file = source.join("Icons.ttf");
        std::fs::write(&file, FONT).unwrap();
        let (added, bytes) = add(&data, &file).unwrap();
        assert_eq!((added.file.as_str(), added.families.clone()), ("Icons.ttf", vec!["lucide".to_string()]));
        assert_eq!(bytes, FONT);
        assert_eq!(list(&data), [added]);
        assert_eq!(remove(&data, "Icons.ttf").unwrap(), ["lucide"]);
        assert!(list(&data).is_empty());
        assert!(source.join("Icons.ttf").exists(), "the original is left alone");
    }

    #[test]
    fn files_that_are_not_fonts_are_refused_with_a_reason() {
        let (data, source) = (scratch("data2"), scratch("source2"));
        let junk = source.join("Fake.ttf");
        std::fs::write(&junk, b"nope").unwrap();
        assert!(add(&data, &junk).unwrap_err().contains("not a usable font"));
        let wrong = source.join("notes.txt");
        std::fs::write(&wrong, FONT).unwrap();
        assert!(add(&data, &wrong).unwrap_err().contains(".ttf"));
        assert!(list(&data).is_empty());
    }

    #[test]
    fn removing_cannot_leave_the_fonts_folder() {
        let data = scratch("data3");
        assert!(remove(&data, "../secret.ttf").is_err() && read(&data, "..\\secret.ttf").is_err());
        assert!(remove(&data, "missing.ttf").is_err());
    }
}
