use std::path::Path;

pub async fn write_text(path: &str, text: &str) -> Result<(), String> {
    let target = Path::new(path);
    let temporary = target.with_extension("palto-tmp");
    tokio::fs::write(&temporary, text).await.map_err(|e| format!("Cannot write {path} ({e}). Check that the folder exists."))?;
    tokio::fs::rename(&temporary, target).await.map_err(|e| {
        let _ = std::fs::remove_file(&temporary);
        format!("Cannot replace {path} ({e}).")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_text_is_replaced_whole_and_leaves_nothing_behind() {
        let dir = std::env::temp_dir().join(format!("palto-text-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("slide.txt");
        let path = file.to_str().unwrap();
        write_text(path, "First line\nSecond line").await.unwrap();
        write_text(path, "Next").await.unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "Next");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        assert!(write_text(dir.join("missing").join("slide.txt").to_str().unwrap(), "x").await.is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
