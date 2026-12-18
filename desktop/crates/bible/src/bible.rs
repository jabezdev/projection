use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::OnceLock;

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copyright: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    #[serde(default)]
    pub licensed: bool,
    #[serde(default)]
    pub online: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verse {
    pub book: u8,
    pub chapter: u16,
    pub verse: u16,
    pub text: String,
    pub red_letter: Vec<(usize, usize)>,
}

pub struct Bible {
    pub info: BibleInfo,
    verses: Vec<Verse>,
    chapters: HashMap<(u8, u16), (usize, usize)>,
    folded: OnceLock<Vec<String>>,
}

impl Bible {
    pub fn new(info: BibleInfo, mut verses: Vec<Verse>) -> Self {
        verses.sort_by_key(|v| (v.book, v.chapter, v.verse));
        verses.dedup_by_key(|v| (v.book, v.chapter, v.verse));
        let mut chapters: HashMap<(u8, u16), (usize, usize)> = HashMap::new();
        for (i, v) in verses.iter().enumerate() {
            chapters.entry((v.book, v.chapter)).and_modify(|r| r.1 = i + 1).or_insert((i, i + 1));
        }
        Self { info, verses, chapters, folded: OnceLock::new() }
    }

    pub fn verses(&self) -> &[Verse] {
        &self.verses
    }

    pub(crate) fn folded_texts(&self) -> &[String] {
        self.folded.get_or_init(|| self.verses.iter().map(|v| fold(&v.text)).collect())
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
        crate::search::search_in_bible(self, query, crate::search::SearchScope::All, limit)
            .1
            .into_iter()
            .map(|(v, _)| v)
            .collect()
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
        if let Some(license) = &info.license {
            writeln!(out, "#license\t{}", license.replace(['\t', '\n', '\r'], " "))?;
        }
        if let Some(copyright) = &info.copyright {
            writeln!(out, "#copyright\t{}", copyright.replace(['\t', '\n', '\r'], " "))?;
        }
        if let Some(publisher) = &info.publisher {
            writeln!(out, "#publisher\t{}", publisher.replace(['\t', '\n', '\r'], " "))?;
        }
        if info.licensed {
            writeln!(out, "#licensed\ttrue")?;
        }
        for v in &self.verses {
            if v.red_letter.is_empty() {
                writeln!(out, "{}\t{}\t{}\t{}", v.book, v.chapter, v.verse, v.text)?;
            } else {
                writeln!(out, "{}\t{}\t{}\t{}\t{}", v.book, v.chapter, v.verse, v.text, crate::red_letter::format_ranges(&v.red_letter))?;
            }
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
            license: None,
            copyright: None,
            publisher: None,
            licensed: false,
            online: false,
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
                    "license" if !value.is_empty() => info.license = Some(value),
                    "copyright" if !value.is_empty() => info.copyright = Some(value),
                    "publisher" if !value.is_empty() => info.publisher = Some(value),
                    "licensed" => info.licensed = value == "true",
                    _ => {}
                }
                continue;
            }
            let mut cols = line.splitn(5, '\t');
            let (Some(b), Some(c), Some(v), Some(t)) = (cols.next(), cols.next(), cols.next(), cols.next()) else { continue };
            let red_letter = cols.next().map(crate::red_letter::parse_ranges).unwrap_or_default();
            verses.push(Verse { book: b.parse()?, chapter: c.parse()?, verse: v.parse()?, text: t.to_string(), red_letter });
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
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ă' | 'ą' | 'Á' | 'À' | 'Â' | 'Ä' | 'Ã' | 'Å' | 'Ă' | 'Ą' => out.push('a'),
            'é' | 'è' | 'ê' | 'ë' | 'ě' | 'ę' | 'É' | 'È' | 'Ê' | 'Ë' | 'Ě' | 'Ę' => out.push('e'),
            'í' | 'ì' | 'î' | 'ï' | 'ī' | 'Í' | 'Ì' | 'Î' | 'Ï' | 'Ī' => out.push('i'),
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ő' | 'Ó' | 'Ò' | 'Ô' | 'Ö' | 'Õ' | 'Ø' | 'Ő' => out.push('o'),
            'ú' | 'ù' | 'û' | 'ü' | 'ů' | 'ű' | 'Ú' | 'Ù' | 'Û' | 'Ü' | 'Ů' | 'Ű' => out.push('u'),
            'ñ' | 'ń' | 'ň' | 'Ñ' | 'Ń' | 'Ň' => out.push('n'),
            'ç' | 'ć' | 'č' | 'Ç' | 'Ć' | 'Č' => out.push('c'),
            'ş' | 'ș' | 'ś' | 'š' | 'Ş' | 'Ș' | 'Ś' | 'Š' => out.push('s'),
            'ţ' | 'ț' | 'ť' | 'Ţ' | 'Ț' | 'Ť' => out.push('t'),
            'ý' | 'ÿ' | 'Ý' | 'Ÿ' => out.push('y'),
            'ź' | 'ż' | 'ž' | 'Ź' | 'Ż' | 'Ž' => out.push('z'),
            'ł' | 'Ł' => out.push('l'),
            'ř' | 'Ř' => out.push('r'),
            'ď' | 'Ď' => out.push('d'),
            'ß' => out.push_str("ss"),
            'æ' | 'Æ' => out.push_str("ae"),
            'œ' | 'Œ' => out.push_str("oe"),
            '\'' | '’' | '‘' | ',' | '.' | ';' | ':' | '!' | '?' | '"' | '“' | '”' | '(' | ')' | '[' | ']' | '—' | '–' => {}
            c => {
                for lc in c.to_lowercase() {
                    out.push(lc);
                }
            }
        }
    }
    out
}
