use std::io::Read;
use std::path::Path;

use anyhow::Context;

const LIMIT: u64 = 64 * 1024 * 1024;

pub struct Package {
    archive: zip::ZipArchive<std::fs::File>,
}

impl Package {
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let file = std::fs::File::open(path).with_context(|| format!("Opening {}", path.display()))?;
        let archive = zip::ZipArchive::new(file).with_context(|| format!("{} is not an Office file", path.display()))?;
        Ok(Self { archive })
    }

    pub fn text(&mut self, name: &str) -> anyhow::Result<Option<String>> {
        let Ok(entry) = self.archive.by_name(name) else { return Ok(None) };
        let mut text = String::new();
        entry.take(LIMIT).read_to_string(&mut text).with_context(|| format!("Reading {name}"))?;
        Ok(Some(text))
    }

    pub fn required(&mut self, name: &str) -> anyhow::Result<String> {
        self.text(name)?.with_context(|| format!("The file has no {name}, so it is not a complete Office file"))
    }
}
