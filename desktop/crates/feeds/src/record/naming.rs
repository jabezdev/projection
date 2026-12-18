use std::path::{Path, PathBuf};

pub fn safe_name(name: &str) -> String {
    let cleaned: String = name.chars().map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') { c } else { ' ' }).collect();
    let cleaned = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.is_empty() {
        "Output".into()
    } else {
        cleaned
    }
}

pub fn file_path(folder: &Path, output_name: &str, stamp: &str, alpha: bool) -> PathBuf {
    let extension = if alpha { "mov" } else { "mp4" };
    let base = format!("PALTO {} {stamp}", safe_name(output_name));
    let first = folder.join(format!("{base}.{extension}"));
    if !first.exists() {
        return first;
    }
    (2..).map(|n| folder.join(format!("{base} {n}.{extension}"))).find(|p| !p.exists()).unwrap_or(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_safe_for_every_file_system() {
        assert_eq!(safe_name("Lower third: \"Hall\"/2"), "Lower third Hall 2");
        assert_eq!(safe_name("???"), "Output");
    }

    #[test]
    fn paths_use_the_container_for_the_kind_and_never_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let first = file_path(dir.path(), "Feed", "2026-12-20 10.00.00", false);
        assert!(first.ends_with("PALTO Feed 2026-12-20 10.00.00.mp4"));
        std::fs::write(&first, "x").unwrap();
        assert!(file_path(dir.path(), "Feed", "2026-12-20 10.00.00", false).ends_with("PALTO Feed 2026-12-20 10.00.00 2.mp4"));
        assert!(file_path(dir.path(), "Feed", "2026-12-20 10.00.00", true).to_string_lossy().ends_with(".mov"));
    }
}
