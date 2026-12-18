use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::bible::{Bible, BibleInfo, Verse};
use crate::versification::Versification;

pub const CACHE_TTL_MS: i64 = 28 * 24 * 60 * 60 * 1000;
const SOURCES_FILE: &str = "online-sources.json";
const CACHE_DIR: &str = "online-cache";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OnlineSourceKind {
    HelloAo,
    ApiBible,
    Esv,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OnlineBible {
    pub id: String,
    pub source: OnlineSourceKind,
    pub remote_id: String,
    pub name: String,
    pub abbreviation: String,
    pub language: String,
    #[serde(default)]
    pub licensed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copyright: Option<String>,
}

impl OnlineBible {
    pub fn to_bible_info(&self) -> BibleInfo {
        BibleInfo {
            id: self.id.clone(),
            name: self.name.clone(),
            abbreviation: self.abbreviation.clone(),
            language: self.language.clone(),
            bundled: false,
            versification: Versification::English,
            license: Some(if self.licensed { "Licensed (Online)".into() } else { "Online".into() }),
            copyright: self.copyright.clone(),
            publisher: None,
            licensed: self.licensed,
            online: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct OnlineSourcesConfig {
    pub esv_key: String,
    pub api_bible_key: String,
    pub enabled: Vec<OnlineBible>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct CachedChapter {
    fetched_at_ms: i64,
    verses: Vec<CachedVerse>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CachedVerse {
    book: u8,
    chapter: u16,
    verse: u16,
    text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    red_letter: Vec<(usize, usize)>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct CachedBibleFile {
    chapters: HashMap<String, CachedChapter>,
}

pub fn load_online_config(dir: &Path) -> OnlineSourcesConfig {
    let path = dir.join(SOURCES_FILE);
    std::fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn save_online_config(dir: &Path, config: &OnlineSourcesConfig) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(SOURCES_FILE);
    let tmp = dir.join(format!("{SOURCES_FILE}.tmp"));
    std::fs::write(&tmp, serde_json::to_vec_pretty(config)?)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

fn cache_file_path(dir: &Path, id: &str) -> PathBuf {
    let safe: String = id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
    dir.join(CACHE_DIR).join(format!("{safe}.json"))
}

pub fn load_cached_bible(dir: &Path, entry: &OnlineBible, now_ms: i64) -> Bible {
    let path = cache_file_path(dir, &entry.id);
    let file: CachedBibleFile = std::fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let mut verses = Vec::new();
    for ch in file.chapters.values() {
        if now_ms > 0 && ch.fetched_at_ms > 0 && now_ms - ch.fetched_at_ms > CACHE_TTL_MS {
            continue;
        }
        for v in &ch.verses {
            verses.push(Verse {
                book: v.book,
                chapter: v.chapter,
                verse: v.verse,
                text: v.text.clone(),
                red_letter: v.red_letter.clone(),
            });
        }
    }
    Bible::new(entry.to_bible_info(), verses)
}

pub fn store_cached_chapter(dir: &Path, id: &str, book: u8, chapter: u16, verses: &[Verse], now_ms: i64) -> Result<()> {
    let cache_dir = dir.join(CACHE_DIR);
    std::fs::create_dir_all(&cache_dir)?;
    let path = cache_file_path(dir, id);
    let mut file: CachedBibleFile = std::fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let key = format!("{book}:{chapter}");
    file.chapters.insert(
        key,
        CachedChapter {
            fetched_at_ms: now_ms,
            verses: verses
                .iter()
                .map(|v| CachedVerse {
                    book: v.book,
                    chapter: v.chapter,
                    verse: v.verse,
                    text: v.text.clone(),
                    red_letter: v.red_letter.clone(),
                })
                .collect(),
        },
    );
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec(&file)?)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

pub fn clear_online_cache(dir: &Path) -> Result<usize> {
    let cache_dir = dir.join(CACHE_DIR);
    if !cache_dir.exists() {
        return Ok(0);
    }
    let mut removed = 0usize;
    for entry in std::fs::read_dir(&cache_dir)? {
        let entry = entry?;
        if entry.path().is_file() {
            std::fs::remove_file(entry.path())?;
            removed += 1;
        }
    }
    Ok(removed)
}

pub fn parse_helloao_chapter(book: u8, chapter: u16, json: &str) -> Result<Vec<Verse>> {
    let value: serde_json::Value = serde_json::from_str(json).context("parse HelloAO chapter JSON")?;
    let content = value
        .pointer("/chapter/content")
        .and_then(|v| v.as_array())
        .context("HelloAO response missing chapter.content")?;
    let mut verses = Vec::new();
    for item in content {
        if item.get("type").and_then(|v| v.as_str()) != Some("verse") {
            continue;
        }
        let Some(number) = item.get("number").and_then(|v| v.as_u64()).and_then(|n| u16::try_from(n).ok()) else {
            continue;
        };
        let Some(parts) = item.get("content").and_then(|v| v.as_array()) else { continue };
        let mut segments: Vec<(String, bool)> = Vec::new();
        for part in parts {
            if let Some(text) = part.as_str() {
                segments.push((text.to_string(), false));
            } else if let Some(text) = part.get("text").and_then(|v| v.as_str()) {
                let red = part.get("wordsOfJesus").and_then(|v| v.as_bool()).unwrap_or(false);
                segments.push((text.to_string(), red));
            }
        }
        let (text, red_letter) = crate::red_letter::clean_with_red_letter(&segments);
        if !text.is_empty() {
            verses.push(Verse { book, chapter, verse: number, text, red_letter });
        }
    }
    Ok(verses)
}

pub fn parse_bracketed_verses(book: u8, chapter: u16, raw: &str) -> Vec<Verse> {
    let mut verses = Vec::new();
    let mut current: Option<u16> = None;
    let mut buf = String::new();
    let mut rest = raw;

    let flush = |current: &mut Option<u16>, buf: &mut String, verses: &mut Vec<Verse>| {
        if let Some(v) = current.take() {
            let text = buf.split_whitespace().collect::<Vec<_>>().join(" ");
            if !text.is_empty() {
                verses.push(Verse { book, chapter, verse: v, text, red_letter: Vec::new() });
            }
        }
        buf.clear();
    };

    while let Some(open) = rest.find('[') {
        let before = &rest[..open];
        if current.is_some() {
            buf.push_str(before);
        }
        let after = &rest[open + 1..];
        let Some(close) = after.find(']') else {
            if current.is_some() {
                buf.push('[');
                buf.push_str(after);
            }
            rest = "";
            break;
        };
        let token = after[..close].trim();
        if !token.is_empty() && token.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(num) = token.parse::<u16>() {
                flush(&mut current, &mut buf, &mut verses);
                current = Some(num);
                rest = &after[close + 1..];
                continue;
            }
        }
        if current.is_some() {
            buf.push('[');
            buf.push_str(token);
            buf.push(']');
        }
        rest = &after[close + 1..];
    }
    if current.is_some() {
        buf.push_str(rest);
    }
    flush(&mut current, &mut buf, &mut verses);
    verses
}

pub fn parse_esv_response(book: u8, chapter: u16, json: &str) -> Result<Vec<Verse>> {
    let value: serde_json::Value = serde_json::from_str(json).context("parse ESV JSON")?;
    let joined = value
        .get("passages")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|p| p.as_str()).collect::<Vec<_>>().join(" "))
        .unwrap_or_default();
    Ok(parse_bracketed_verses(book, chapter, &joined))
}

pub fn parse_api_bible_chapter(book: u8, chapter: u16, json: &str) -> Result<Vec<Verse>> {
    let value: serde_json::Value = serde_json::from_str(json).context("parse API.Bible JSON")?;
    let content = value
        .pointer("/data/content")
        .and_then(|v| v.as_str())
        .context("API.Bible response missing data.content")?;
    Ok(parse_bracketed_verses(book, chapter, content))
}
