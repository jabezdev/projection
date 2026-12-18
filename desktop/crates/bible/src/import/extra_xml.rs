use anyhow::Result;
use quick_xml::events::Event;
use quick_xml::Reader;

use super::xml::{attribute, local};
use super::Parsed;
use crate::bible::Verse;
use crate::books::by_code;
use crate::red_letter::clean_with_red_letter;
use crate::reference::find_book;

pub(super) fn parse_opensong(text: &str) -> Result<Parsed> {
    let mut reader = Reader::from_str(text);
    let mut parsed = Parsed { name: None, abbreviation: None, language: None, verses: Vec::new() };
    let (mut book, mut chapter) = (None::<u8>, 0u16);
    let mut verse: Option<u16> = None;
    let mut buffer = String::new();
    let mut book_idx = 0u8;

    loop {
        match reader.read_event()? {
            Event::Start(e) => match local(&e).to_lowercase().as_str() {
                "bible" => {
                    parsed.name = attribute(&e, "name").or_else(|| attribute(&e, "translation"));
                    parsed.abbreviation = attribute(&e, "abbreviation");
                    parsed.language = attribute(&e, "language");
                }
                "b" => {
                    book = attribute(&e, "n")
                        .and_then(|n| find_book(&n).ok())
                        .or_else(|| (book_idx < 66).then_some(book_idx));
                    book_idx = book_idx.saturating_add(1);
                }
                "c" => chapter = attribute(&e, "n").and_then(|n| n.parse().ok()).unwrap_or(0),
                "v" => {
                    verse = attribute(&e, "n").and_then(|n| n.parse().ok());
                    buffer.clear();
                }
                _ => {}
            },
            Event::Text(t) if verse.is_some() => buffer.push_str(&t.xml10_content()),
            Event::GeneralRef(r) if verse.is_some() => {
                if let Some(c) = r.resolve_char_ref()? {
                    buffer.push(c);
                } else if let Some(v) = quick_xml::escape::resolve_predefined_entity(&r) {
                    buffer.push_str(v);
                }
            }
            Event::End(e) if e.local_name().as_ref().eq_ignore_ascii_case("v") => {
                if let (Some(b), Some(v)) = (book, verse.take()) {
                    let (clean, red_letter) = clean_with_red_letter(&[(std::mem::take(&mut buffer), false)]);
                    if !clean.is_empty() && chapter > 0 {
                        parsed.verses.push(Verse { book: b, chapter, verse: v, text: clean, red_letter });
                    }
                }
                buffer.clear();
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(parsed)
}

pub(super) fn parse_beblia(text: &str) -> Result<Parsed> {
    let mut reader = Reader::from_str(text);
    let mut parsed = Parsed { name: None, abbreviation: None, language: None, verses: Vec::new() };
    let (mut book, mut chapter) = (None::<u8>, 0u16);
    let mut verse: Option<u16> = None;
    let mut buffer = String::new();

    loop {
        match reader.read_event()? {
            Event::Start(e) => match local(&e).to_lowercase().as_str() {
                "bible" => {
                    parsed.name = attribute(&e, "translation");
                    parsed.abbreviation = attribute(&e, "abbreviation");
                }
                "book" => {
                    book = attribute(&e, "number")
                        .and_then(|n| n.parse::<u8>().ok())
                        .filter(|n| (1..=66).contains(n))
                        .map(|n| n - 1)
                        .or_else(|| attribute(&e, "id").and_then(|id| by_code(&id)));
                }
                "chapter" => chapter = attribute(&e, "number").and_then(|n| n.parse().ok()).unwrap_or(0),
                "verse" => {
                    verse = attribute(&e, "number").and_then(|n| n.parse().ok());
                    buffer.clear();
                }
                _ => {}
            },
            Event::Text(t) if verse.is_some() => buffer.push_str(&t.xml10_content()),
            Event::GeneralRef(r) if verse.is_some() => {
                if let Some(c) = r.resolve_char_ref()? {
                    buffer.push(c);
                } else if let Some(v) = quick_xml::escape::resolve_predefined_entity(&r) {
                    buffer.push_str(v);
                }
            }
            Event::End(e) if e.local_name().as_ref().eq_ignore_ascii_case("verse") => {
                if let (Some(b), Some(v)) = (book, verse.take()) {
                    let (clean, red_letter) = clean_with_red_letter(&[(std::mem::take(&mut buffer), false)]);
                    if !clean.is_empty() && chapter > 0 {
                        parsed.verses.push(Verse { book: b, chapter, verse: v, text: clean, red_letter });
                    }
                }
                buffer.clear();
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(parsed)
}

pub(super) fn parse_usfx(text: &str) -> Result<Parsed> {
    let mut reader = Reader::from_str(text);
    let mut parsed = Parsed { name: None, abbreviation: None, language: None, verses: Vec::new() };
    let (mut book, mut chapter) = (None::<u8>, 0u16);
    let mut verse: Option<u16> = None;
    let mut segments: Vec<(String, bool)> = Vec::new();
    let mut skip = 0usize;
    let mut red_depth = 0usize;

    let flush = |book: Option<u8>, chapter: u16, verse: &mut Option<u16>, segments: &mut Vec<(String, bool)>, verses: &mut Vec<Verse>| {
        if let (Some(b), Some(v)) = (book, verse.take()) {
            let (clean, red_letter) = clean_with_red_letter(segments);
            if !clean.is_empty() && chapter > 0 {
                verses.push(Verse { book: b, chapter, verse: v, text: clean, red_letter });
            }
        }
        segments.clear();
    };

    loop {
        match reader.read_event()? {
            Event::Start(e) => match local(&e).to_lowercase().as_str() {
                "book" => {
                    flush(book, chapter, &mut verse, &mut segments, &mut parsed.verses);
                    book = attribute(&e, "id").and_then(|id| by_code(&id));
                    chapter = 0;
                }
                "c" => {
                    flush(book, chapter, &mut verse, &mut segments, &mut parsed.verses);
                    chapter = attribute(&e, "id").and_then(|n| n.parse().ok()).unwrap_or(0);
                }
                "v" => {
                    flush(book, chapter, &mut verse, &mut segments, &mut parsed.verses);
                    verse = attribute(&e, "id").and_then(|n| n.split('-').next().and_then(|s| s.parse().ok()));
                }
                "wj" => red_depth += 1,
                "f" | "fe" | "x" | "h" | "toc" | "s" | "mt" | "id" | "rem" => skip += 1,
                _ => {}
            },
            Event::Empty(e) => match local(&e).to_lowercase().as_str() {
                "c" => {
                    flush(book, chapter, &mut verse, &mut segments, &mut parsed.verses);
                    chapter = attribute(&e, "id").and_then(|n| n.parse().ok()).unwrap_or(0);
                }
                "v" => {
                    flush(book, chapter, &mut verse, &mut segments, &mut parsed.verses);
                    verse = attribute(&e, "id").and_then(|n| n.split('-').next().and_then(|s| s.parse().ok()));
                }
                "ve" => flush(book, chapter, &mut verse, &mut segments, &mut parsed.verses),
                _ => {}
            },
            Event::Text(t) if skip == 0 && verse.is_some() => {
                segments.push((t.xml10_content().into_owned(), red_depth > 0));
            }
            Event::GeneralRef(r) if skip == 0 && verse.is_some() => {
                if let Some(c) = r.resolve_char_ref()? {
                    segments.push((c.to_string(), red_depth > 0));
                } else if let Some(v) = quick_xml::escape::resolve_predefined_entity(&r) {
                    segments.push((v.to_string(), red_depth > 0));
                }
            }
            Event::End(e) => match e.local_name().as_ref().to_lowercase().as_str() {
                "wj" => red_depth = red_depth.saturating_sub(1),
                "f" | "fe" | "x" | "h" | "toc" | "s" | "mt" | "id" | "rem" if skip > 0 => skip -= 1,
                "book" => flush(book, chapter, &mut verse, &mut segments, &mut parsed.verses),
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
    }
    flush(book, chapter, &mut verse, &mut segments, &mut parsed.verses);
    Ok(parsed)
}
