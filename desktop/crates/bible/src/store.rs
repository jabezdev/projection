use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};

use crate::bible::{Bible, BibleInfo};
use crate::online_cache::{load_cached_bible, load_online_config, OnlineBible};
use crate::versification::Versification;

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64
}

const BUNDLED: &[(&str, &[u8])] = &[("kjv", include_bytes!("../data/kjv.tsv.gz")), ("adb1905", include_bytes!("../data/adb1905.tsv.gz"))];
const KEEP_LOADED: usize = 3;

pub struct Bibles {
    dir: Option<PathBuf>,
    loaded: Mutex<Vec<Arc<Bible>>>,
    infos: Mutex<Option<Vec<BibleInfo>>>,
}

impl Bibles {
    pub fn new(dir: Option<PathBuf>) -> Self {
        Self { dir, loaded: Mutex::new(Vec::new()), infos: Mutex::new(None) }
    }

    pub fn list(&self) -> Vec<BibleInfo> {
        let mut infos = self.infos.lock().expect("bibles poisoned");
        if let Some(list) = infos.as_ref() {
            return list.clone();
        }
        let mut list: Vec<BibleInfo> = BUNDLED.iter().filter_map(|(_, bytes)| header(bytes, true).ok()).collect();
        if let Some(dir) = &self.dir {
            if let Ok(entries) = std::fs::read_dir(dir) {
                let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(".tsv.gz")).collect();
                files.sort();
                for path in files {
                    if let Ok(info) = std::fs::read(&path).map_err(anyhow::Error::from).and_then(|b| header(&b, false)) {
                        if !list.iter().any(|i| i.id == info.id) {
                            list.push(info);
                        }
                    }
                }
            }
            for online in load_online_config(dir).enabled {
                if !list.iter().any(|i| i.id == online.id) {
                    list.push(online.to_bible_info());
                }
            }
        }
        *infos = Some(list.clone());
        list
    }

    pub fn get(&self, id: &str) -> Option<Arc<Bible>> {
        let mut loaded = self.loaded.lock().expect("bibles poisoned");
        if let Some(i) = loaded.iter().position(|b| b.info.id == id) {
            let bible = loaded.remove(i);
            loaded.insert(0, bible.clone());
            return Some(bible);
        }
        let bible = Arc::new(self.read(id).ok()?);
        loaded.insert(0, bible.clone());
        loaded.truncate(KEEP_LOADED);
        Some(bible)
    }

    fn read(&self, id: &str) -> Result<Bible> {
        if let Some((_, bytes)) = BUNDLED.iter().find(|(b, _)| *b == id) {
            return Bible::from_tsv_gz(bytes, true);
        }
        if let Some(dir) = &self.dir {
            if let Some(online) = load_online_config(dir).enabled.into_iter().find(|o| o.id == id) {
                return Ok(load_cached_bible(dir, &online, now_ms()));
            }
        }
        let path = self.path(id).context("no folder for imported Bibles")?;
        Bible::from_tsv_gz(&std::fs::read(&path).with_context(|| format!("read {}", path.display()))?, false)
    }

    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    pub fn invalidate(&self, id: Option<&str>) {
        if let Some(id) = id {
            self.loaded.lock().expect("bibles poisoned").retain(|b| b.info.id != id);
        } else {
            self.loaded.lock().expect("bibles poisoned").clear();
        }
        *self.infos.lock().expect("bibles poisoned") = None;
    }

    pub fn find_online(&self, id: &str) -> Option<OnlineBible> {
        let dir = self.dir.as_ref()?;
        load_online_config(dir).enabled.into_iter().find(|o| o.id == id)
    }

    pub fn update_license(
        &self,
        id: &str,
        license: Option<String>,
        copyright: Option<String>,
        publisher: Option<String>,
        licensed: bool,
    ) -> Result<BibleInfo> {
        if BUNDLED.iter().any(|(b, _)| *b == id) {
            bail!("Bundled Bibles are public domain");
        }
        let dir = self.dir.as_ref().context("no folder for imported Bibles")?;
        let path = self.path(id).context("no folder for imported Bibles")?;
        let mut bible = self.read(id)?;
        bible.info.license = license.filter(|s| !s.trim().is_empty());
        bible.info.copyright = copyright.filter(|s| !s.trim().is_empty());
        bible.info.publisher = publisher.filter(|s| !s.trim().is_empty());
        bible.info.licensed = licensed;
        let tmp = dir.join(format!("{id}.tsv.gz.tmp"));
        std::fs::write(&tmp, bible.to_tsv_gz()?)?;
        std::fs::rename(&tmp, &path)?;
        self.forget(id);
        Ok(bible.info)
    }

    fn path(&self, id: &str) -> Option<PathBuf> {
        Some(self.dir.as_ref()?.join(format!("{id}.tsv.gz")))
    }

    pub fn import(&self, file: &Path) -> Result<BibleInfo> {
        let bible = crate::import::import_file(file)?;
        self.install(bible, None)
    }

    pub fn install(&self, mut bible: Bible, preferred_id: Option<&str>) -> Result<BibleInfo> {
        let dir = self.dir.as_ref().context("no folder for imported Bibles")?;
        std::fs::create_dir_all(dir)?;
        let base_id = preferred_id
            .filter(|s| !s.trim().is_empty())
            .or_else(|| (!bible.info.id.trim().is_empty()).then_some(bible.info.id.as_str()))
            .unwrap_or(&bible.info.abbreviation);
        let mut id = slug(base_id);
        if BUNDLED.iter().any(|(b, _)| *b == id) {
            id = format!("{id}-own");
        }
        bible.info.id = id.clone();
        bible.info.bundled = false;
        let path = dir.join(format!("{id}.tsv.gz"));
        let tmp = dir.join(format!("{id}.tsv.gz.tmp"));
        std::fs::write(&tmp, bible.to_tsv_gz()?)?;
        std::fs::rename(&tmp, &path)?;
        self.forget(&id);
        Ok(bible.info.clone())
    }

    pub fn is_licensed(&self, id: &str) -> bool {
        self.list().iter().find(|b| b.id == id).is_some_and(|b| b.licensed || b.online)
    }

    pub fn set_versification(&self, id: &str, versification: Versification) -> Result<BibleInfo> {
        if BUNDLED.iter().any(|(b, _)| *b == id) {
            bail!("Bundled Bibles use fixed versification");
        }
        let dir = self.dir.as_ref().context("no folder for imported Bibles")?;
        let path = self.path(id).context("no folder for imported Bibles")?;
        let mut bible = self.read(id)?;
        bible.info.versification = versification;
        let tmp = dir.join(format!("{id}.tsv.gz.tmp"));
        std::fs::write(&tmp, bible.to_tsv_gz()?)?;
        std::fs::rename(&tmp, &path)?;
        self.forget(id);
        Ok(bible.info)
    }

    pub fn remove(&self, id: &str) -> Result<()> {
        if BUNDLED.iter().any(|(b, _)| *b == id) {
            bail!("Bundled Bibles cannot be removed");
        }
        if let Some(path) = self.path(id) {
            if path.exists() {
                std::fs::remove_file(path)?;
            }
        }
        self.forget(id);
        Ok(())
    }

    fn forget(&self, id: &str) {
        self.loaded.lock().expect("bibles poisoned").retain(|b| b.info.id != id);
        *self.infos.lock().expect("bibles poisoned") = None;
    }

    pub fn fallback(&self, language: Option<&str>) -> Option<String> {
        let list = self.list();
        language
            .and_then(|l| list.iter().find(|b| b.bundled && b.language == l))
            .or_else(|| list.first())
            .map(|b| b.id.clone())
    }
}

fn header(bytes: &[u8], bundled: bool) -> Result<BibleInfo> {
    use std::io::{BufRead, BufReader};
    let mut info = BibleInfo {
        id: String::new(),
        name: String::new(),
        abbreviation: String::new(),
        language: "en".into(),
        bundled,
        versification: Versification::English,
        license: None,
        copyright: None,
        publisher: None,
        licensed: false,
        online: false,
    };
    let reader = BufReader::new(flate2::read::GzDecoder::new(bytes));
    for line in reader.lines() {
        let line = line?;
        let Some(meta) = line.strip_prefix('#') else { break };
        let (key, value) = meta.split_once('\t').unwrap_or((meta, ""));
        match key {
            "id" => info.id = value.into(),
            "name" => info.name = value.into(),
            "abbreviation" => info.abbreviation = value.into(),
            "language" => info.language = value.into(),
            "versification" => {
                if let Some(v) = Versification::parse(value) {
                    info.versification = v;
                }
            }
            "license" if !value.is_empty() => info.license = Some(value.into()),
            "copyright" if !value.is_empty() => info.copyright = Some(value.into()),
            "publisher" if !value.is_empty() => info.publisher = Some(value.into()),
            "licensed" => info.licensed = value == "true",
            _ => {}
        }
    }
    anyhow::ensure!(!info.id.is_empty(), "bible data has no id");
    Ok(info)
}

fn slug(text: &str) -> String {
    let s: String = text.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let s = s.trim_matches('-').to_string();
    if s.is_empty() { "bible".into() } else { s }
}

impl Default for Bibles {
    fn default() -> Self {
        Self::new(None)
    }
}

