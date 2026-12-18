use std::collections::HashMap;
use std::path::Path;

use protocol::{TextFileDef, TextFormat};

pub fn render(text: &str, format: TextFormat) -> String {
    let text = text.trim_end();
    match format {
        TextFormat::Text => text.to_string(),
        TextFormat::Subtitles if text.is_empty() => String::new(),
        TextFormat::Subtitles => format!("1\n00:00:00,000 --> 99:59:59,000\n{text}\n"),
    }
}

fn write_atomic(path: &Path, content: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let mut temp = path.as_os_str().to_owned();
    temp.push(".tmp");
    std::fs::write(&temp, content)?;
    std::fs::rename(&temp, path)
}

#[derive(Default)]
pub struct TextFiles {
    written: HashMap<String, (String, String)>,
}

impl TextFiles {
    pub fn update(&mut self, id: &str, def: &TextFileDef, text: &str) -> Result<bool, String> {
        let content = render(text, def.format);
        let key = (def.path.clone(), content.clone());
        if self.written.get(id) == Some(&key) {
            return Ok(false);
        }
        write_atomic(Path::new(&def.path), &content).map_err(|e| format!("Writing {}: {e}", def.path))?;
        self.written.insert(id.to_string(), key);
        Ok(true)
    }

    pub fn retain(&mut self, keep: impl Fn(&str) -> bool) {
        self.written.retain(|id, _| keep(id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtitles_wrap_the_words_in_one_cue_and_clear_when_empty() {
        assert_eq!(render("Amazing grace\nHow sweet\n", TextFormat::Subtitles), "1\n00:00:00,000 --> 99:59:59,000\nAmazing grace\nHow sweet\n");
        assert_eq!(render("Amazing grace\n", TextFormat::Text), "Amazing grace");
        assert_eq!(render("", TextFormat::Subtitles), "");
    }

    #[test]
    fn a_file_is_only_rewritten_when_the_words_or_the_path_change() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("deep/now.txt");
        let def = TextFileDef { path: path.display().to_string(), format: TextFormat::Text };
        let mut files = TextFiles::default();
        assert_eq!(files.update("a", &def, "One"), Ok(true));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "One");
        assert_eq!(files.update("a", &def, "One"), Ok(false));
        assert_eq!(files.update("a", &def, "Two"), Ok(true));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "Two");
        assert!(!dir.path().join("deep/now.txt.tmp").exists());
        files.retain(|_| false);
        assert_eq!(files.update("a", &def, "Two"), Ok(true));
    }

    #[test]
    fn an_unwritable_path_says_what_failed() {
        let dir = tempfile::tempdir().unwrap();
        let blocked = dir.path().join("file");
        std::fs::write(&blocked, "x").unwrap();
        let def = TextFileDef { path: blocked.join("now.txt").display().to_string(), format: TextFormat::Text };
        assert!(TextFiles::default().update("a", &def, "One").unwrap_err().starts_with("Writing "));
    }
}
