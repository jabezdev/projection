use std::collections::HashMap;
use std::io::{Read, Write};

use anyhow::{Context, Result};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};

use crate::versification::{detect_versification, Versification};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BibleInfo {
    pub id: String,
    pub name: String,
    pub abbreviation: String,
    pub language: String,
    pub bundled: bool,
    #[serde(default)]
    pub versification: Versification,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verse {
    pub book: u8,
    pub chapter: u16,
    pub verse: u16,
    pub text: String,
}

pub struct Bible {
    pub info: BibleInfo,
    verses: Vec<Verse>,
    chapters: HashMap<(u8, u16), (usize, usize)>,
}

impl Bible {
    pub fn new(info: BibleInfo, mut verses: Vec<Verse>) -> Self {
        verses.sort_by_key(|v| (v.book, v.chapter, v.verse));
        verses.dedup_by_key(|v| (v.book, v.chapter, v.verse));
        let mut chapters: HashMap<(u8, u16), (usize, usize)> = HashMap::new();
        for (i, v) in verses.iter().enumerate() {
            chapters.entry((v.book, v.chapter)).and_modify(|r| r.1 = i + 1).or_insert((i, i + 1));
        }
        Self { info, verses, chapters }
    }

    pub fn len(&self) -> usize {
        self.verses.len()
    }

    pub fn is_empty(&self) -> bool {
        self.verses.is_empty()
    }

    pub fn chapter(&self, book: u8, chapter: u16) -> &[Verse] {
        self.chapters.get(&(book, chapter)).map_or(&[], |&(a, b)| &self.verses[a..b])
    }

    pub fn last_chapter(&self, book: u8) -> u16 {
        self.chapters.keys().filter(|(b, _)| *b == book).map(|(_, c)| *c).max().unwrap_or(0)
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<&Verse> {
        let words: Vec<String> = query.split_whitespace().map(fold).filter(|w| !w.is_empty()).collect();
        if words.is_empty() {
            return Vec::new();
        }
        let phrase = words.join(" ");
        let enough = if words.len() >= 3 { words.len() - 1 } else { words.len() };
        let mut tiers: [Vec<&Verse>; 3] = Default::default();
        for v in &self.verses {
            let text = fold(&v.text);
            let tier = if text.contains(&phrase) {
                0
            } else {
                let found = words.iter().filter(|w| text.split(|c: char| !c.is_alphanumeric()).any(|t| t.starts_with(w.as_str()))).count();
                match found {
                    n if n == words.len() => 1,
                    n if n >= enough => 2,
                    _ => continue,
                }
            };
            if tiers[tier].len() < limit {
                tiers[tier].push(v);
            }
            if tiers[0].len() >= limit {
                break;
            }
        }
        let mut found: Vec<&Verse> = tiers.into_iter().flatten().collect();
        found.truncate(limit);
        found
    }

    pub fn verse_counts(&self, book: u8) -> Vec<u16> {
        (1..=self.last_chapter(book)).map(|c| self.chapter(book, c).last().map_or(0, |v| v.verse)).collect()
    }

    pub fn to_tsv_gz(&self) -> Result<Vec<u8>> {
        let mut out = GzEncoder::new(Vec::new(), Compression::best());
        let info = &self.info;
        writeln!(
            out,
            "#id\t{}\n#name\t{}\n#abbreviation\t{}\n#language\t{}\n#versification\t{}",
            info.id,
            info.name,
            info.abbreviation,
            info.language,
            info.versification.as_str()
        )?;
        for v in &self.verses {
            writeln!(out, "{}\t{}\t{}\t{}", v.book, v.chapter, v.verse, v.text)?;
        }
        Ok(out.finish()?)
    }

    pub fn from_tsv_gz(bytes: &[u8], bundled: bool) -> Result<Self> {
        let mut text = String::new();
        GzDecoder::new(bytes).read_to_string(&mut text).context("read bible data")?;
        let mut info = BibleInfo {
            id: String::new(),
            name: String::new(),
            abbreviation: String::new(),
            language: "en".into(),
            bundled,
            versification: Versification::English,
        };
        let mut has_versification = false;
        let mut verses = Vec::new();
        for line in text.lines() {
            if let Some(meta) = line.strip_prefix('#') {
                let (key, value) = meta.split_once('\t').unwrap_or((meta, ""));
                let value = value.to_string();
                match key {
                    "id" => info.id = value,
                    "name" => info.name = value,
                    "abbreviation" => info.abbreviation = value,
                    "language" => info.language = value,
                    "versification" => {
                        if let Some(v) = Versification::parse(&value) {
                            info.versification = v;
                            has_versification = true;
                        }
                    }
                    _ => {}
                }
                continue;
            }
            let mut cols = line.splitn(4, '\t');
            let (Some(b), Some(c), Some(v), Some(t)) = (cols.next(), cols.next(), cols.next(), cols.next()) else { continue };
            verses.push(Verse { book: b.parse()?, chapter: c.parse()?, verse: v.parse()?, text: t.to_string() });
        }
        anyhow::ensure!(!info.id.is_empty(), "bible data has no id");
        let mut bible = Self::new(info, verses);
        if !has_versification {
            bible.info.versification = detect_versification(&bible);
        }
        Ok(bible)
    }
}

pub(crate) fn fold(text: &str) -> String {
    text.chars()
        .filter_map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'Á' | 'À' | 'Â' | 'Ä' => Some('a'),
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => Some('e'),
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => Some('i'),
            'ó' | 'ò' | 'ô' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Ö' => Some('o'),
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => Some('u'),
            'ñ' | 'Ñ' => Some('n'),
            '\'' | '’' | '‘' | ',' | '.' | ';' | ':' | '!' | '?' | '"' | '“' | '”' => None,
            c => Some(c.to_ascii_lowercase()),
        })
        .collect::<String>()
        .to_lowercase()
}
