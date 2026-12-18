use std::io::Read;
use std::path::Path;

use anyhow::{bail, Context, Result};
use serde::Deserialize;

use crate::bible::{Bible, BibleInfo, Verse};

mod extra_xml;
mod osis;
mod usfm;
mod zefania;
mod xml;

pub(crate) struct Parsed {
    pub name: Option<String>,
    pub abbreviation: Option<String>,
    pub language: Option<String>,
    pub verses: Vec<Verse>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PackManifest {
    id: Option<String>,
    name: Option<String>,
    abbreviation: Option<String>,
    language: Option<String>,
    license: Option<String>,
    copyright: Option<String>,
    publisher: Option<String>,
    #[serde(default)]
    licensed: bool,
    versification: Option<String>,
}

pub fn import_file(path: &Path) -> Result<Bible> {
    let bytes = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Bible").to_string();
    import_bytes(&bytes, &stem)
}

pub fn import_bytes(bytes: &[u8], fallback_name: &str) -> Result<Bible> {
    if bytes.starts_with(b"PK") {
        let (parsed, manifest) = from_zip(bytes)?;
        let mut bible = finish(parsed, fallback_name)?;
        if let Some(m) = manifest {
            if let Some(id) = m.id.filter(|s| !s.trim().is_empty()) {
                bible.info.id = id.trim().to_string();
            }
            if let Some(name) = m.name.filter(|s| !s.trim().is_empty()) {
                bible.info.name = name.trim().to_string();
            }
            if let Some(abbr) = m.abbreviation.filter(|s| !s.trim().is_empty()) {
                bible.info.abbreviation = abbr.trim().to_string();
            }
            if let Some(lang) = m.language.filter(|s| !s.trim().is_empty()) {
                bible.info.language = lang.trim().to_lowercase();
            }
            bible.info.license = m.license.filter(|s| !s.trim().is_empty());
            bible.info.copyright = m.copyright.filter(|s| !s.trim().is_empty());
            bible.info.publisher = m.publisher.filter(|s| !s.trim().is_empty());
            bible.info.licensed = m.licensed;
            if let Some(v) = m.versification.as_deref().and_then(crate::versification::Versification::parse) {
                bible.info.versification = v;
            }
        }
        return Ok(bible);
    }
    let parsed = from_text(&String::from_utf8_lossy(bytes))?;
    finish(parsed, fallback_name)
}

pub(crate) fn from_text(text: &str) -> Result<Parsed> {
    let head: String = text.chars().take(4000).collect();
    if head.contains("<osis") {
        osis::parse(text)
    } else if head.contains("<usfx") || head.contains("<USFX") {
        extra_xml::parse_usfx(text)
    } else if head.contains("<XMLBIBLE") || head.contains("<xmlbible") {
        zefania::parse(text)
    } else if head.contains("<bible") && head.contains("<testament") {
        extra_xml::parse_beblia(text)
    } else if head.contains("<bible") && (head.contains("<b ") || head.contains("<b>")) {
        extra_xml::parse_opensong(text)
    } else if head.contains("\\id ") || head.contains("\\c ") {
        Ok(usfm::parse(&[text.to_string()]))
    } else {
        bail!("This is not an OSIS, USFX, Zefania, OpenSong, Beblia or USFM Bible")
    }
}

fn from_zip(bytes: &[u8]) -> Result<(Parsed, Option<PackManifest>)> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).context("open zip")?;
    let mut usfm = Vec::new();
    let mut xml = None;
    let mut manifest = None;
    let mut tsv_gz = None;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let name = file.name()?.to_lowercase();
        if file.is_dir() {
            continue;
        }
        let mut raw = Vec::new();
        file.read_to_end(&mut raw)?;
        if name == "manifest.json" || name.ends_with("/manifest.json") {
            manifest = serde_json::from_slice::<PackManifest>(&raw).ok();
            continue;
        }
        if name.ends_with(".tsv.gz") && tsv_gz.is_none() {
            tsv_gz = Some(raw);
            continue;
        }
        let text = String::from_utf8_lossy(&raw).into_owned();
        if name.ends_with(".usfm") || name.ends_with(".sfm") || (name.ends_with(".txt") && text.contains("\\id ")) {
            usfm.push(text);
        } else if name.ends_with(".xml") && xml.is_none() {
            xml = Some(text);
        }
    }
    if let Some(raw) = tsv_gz {
        let bible = Bible::from_tsv_gz(&raw, false)?;
        let parsed = Parsed {
            name: Some(bible.info.name.clone()),
            abbreviation: Some(bible.info.abbreviation.clone()),
            language: Some(bible.info.language.clone()),
            verses: bible.verses().to_vec(),
        };
        return Ok((parsed, manifest));
    }
    if !usfm.is_empty() {
        return Ok((usfm::parse(&usfm), manifest));
    }
    match xml {
        Some(text) => Ok((from_text(&text)?, manifest)),
        None => bail!("The archive has no supported Bible files"),
    }
}

fn finish(parsed: Parsed, stem: &str) -> Result<Bible> {
    if parsed.verses.len() < 100 {
        bail!("Only {} verses were found; is this a whole Bible?", parsed.verses.len());
    }
    let name = parsed.name.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| stem.to_string());
    let abbreviation = parsed
        .abbreviation
        .filter(|a| !a.trim().is_empty() && a.len() <= 12)
        .unwrap_or_else(|| abbreviate(&name));
    let language = parsed.language.map(|l| l.to_lowercase()).filter(|l| !l.is_empty()).unwrap_or_else(|| "en".into());
    let info = BibleInfo {
        id: String::new(),
        name: name.trim().to_string(),
        abbreviation: abbreviation.trim().to_string(),
        language,
        bundled: false,
        versification: crate::versification::Versification::English,
        license: None,
        copyright: None,
        publisher: None,
        licensed: false,
        online: false,
    };
    let mut bible = Bible::new(info, parsed.verses);
    bible.info.versification = crate::versification::detect_versification(&bible);
    Ok(bible)
}

fn abbreviate(name: &str) -> String {
    let letters: String = name.split_whitespace().filter_map(|w| w.chars().next()).filter(|c| c.is_alphanumeric()).collect();
    if letters.len() >= 2 { letters.to_uppercase() } else { name.chars().take(6).collect() }
}
