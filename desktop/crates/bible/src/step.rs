use anyhow::{anyhow, bail, Result};
use serde::{Deserialize, Serialize};

use crate::bible::Bible;
use crate::books::book;
use crate::reference::{format_reference, parse_reference, Span, END};
use crate::store::Bibles;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum VerseStep {
    PrevVerse,
    NextVerse,
    AppendNext,
    ShrinkEnd,
    PrevChapter,
    NextChapter,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VersePlace {
    pub book: u8,
    pub chapter: u16,
    pub verse: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SteppedPassage {
    pub reference: String,
    pub places: Vec<VersePlace>,
    pub focus_index: usize,
    pub focus_label: String,
}

fn expand_places(bible: &Bible, spans: &[Span]) -> Vec<VersePlace> {
    let mut out = Vec::new();
    for span in spans {
        for chapter in span.from.0..=span.to.0 {
            for v in bible.chapter(span.book, chapter) {
                let after = chapter > span.from.0 || v.verse >= span.from.1;
                let before = chapter < span.to.0 || span.to.1 == END || v.verse <= span.to.1;
                if after && before {
                    let place = VersePlace { book: span.book, chapter, verse: v.verse };
                    if !out.contains(&place) {
                        out.push(place);
                    }
                }
            }
        }
    }
    out
}

fn adjacent(bible: &Bible, place: &VersePlace, delta: isize) -> Option<VersePlace> {
    let verses = bible.verses();
    let key = (place.book, place.chapter, place.verse);
    let idx = match verses.binary_search_by_key(&key, |v| (v.book, v.chapter, v.verse)) {
        Ok(i) => i,
        Err(i) => i.min(verses.len().saturating_sub(1)),
    };
    let next_idx = idx.checked_add_signed(delta)?;
    let v = verses.get(next_idx)?;
    Some(VersePlace { book: v.book, chapter: v.chapter, verse: v.verse })
}

fn adjacent_chapter(bible: &Bible, place: &VersePlace, delta: isize) -> Option<VersePlace> {
    let verses = bible.verses();
    if delta > 0 {
        let found = verses.iter().find(|v| (v.book, v.chapter) > (place.book, place.chapter))?;
        Some(VersePlace { book: found.book, chapter: found.chapter, verse: found.verse })
    } else {
        let prev = verses.iter().rev().find(|v| (v.book, v.chapter) < (place.book, place.chapter))?;
        let first = bible.chapter(prev.book, prev.chapter).first()?;
        Some(VersePlace { book: first.book, chapter: first.chapter, verse: first.verse })
    }
}

fn places_to_spans(places: &[VersePlace]) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::new();
    for p in places {
        if let Some(last) = spans.last_mut() {
            if last.book == p.book && last.to.0 == p.chapter && last.to.1 + 1 == p.verse {
                last.to = (p.chapter, p.verse);
                continue;
            }
        }
        spans.push(Span { book: p.book, from: (p.chapter, p.verse), to: (p.chapter, p.verse) });
    }
    spans
}

fn place_label(place: &VersePlace, language: &str) -> String {
    let Some(info) = book(place.book) else { return String::new() };
    if info.single_chapter() {
        format!("{} {}", info.name(language), place.verse)
    } else {
        format!("{} {}:{}", info.name(language), place.chapter, place.verse)
    }
}

pub fn step_reference(bibles: &Bibles, reference: &str, translation: &str, action: VerseStep) -> Result<SteppedPassage> {
    let bible = bibles
        .get(translation)
        .or_else(|| bibles.fallback(None).and_then(|id| bibles.get(&id)))
        .ok_or_else(|| anyhow!("No Bible is installed"))?;
    let spans = parse_reference(reference)?;
    let mut places = expand_places(&bible, &spans);
    if places.is_empty() {
        bail!("No verses matched {}", reference.trim());
    }

    let focus_index = match action {
        VerseStep::NextVerse => {
            let last = places.last().expect("non-empty");
            let next = adjacent(&bible, last, 1).ok_or_else(|| anyhow!("Already at the last verse"))?;
            places = vec![next];
            0
        }
        VerseStep::PrevVerse => {
            let first = places.first().expect("non-empty");
            let prev = adjacent(&bible, first, -1).ok_or_else(|| anyhow!("Already at the first verse"))?;
            places = vec![prev];
            0
        }
        VerseStep::AppendNext => {
            let last = places.last().expect("non-empty");
            let next = adjacent(&bible, last, 1).ok_or_else(|| anyhow!("Already at the last verse"))?;
            if !places.contains(&next) {
                places.push(next);
            }
            places.len() - 1
        }
        VerseStep::ShrinkEnd => {
            if places.len() > 1 {
                places.pop();
            }
            places.len() - 1
        }
        VerseStep::NextChapter => {
            let last = places.last().expect("non-empty");
            let next = adjacent_chapter(&bible, last, 1).ok_or_else(|| anyhow!("Already at the last chapter"))?;
            places = vec![next];
            0
        }
        VerseStep::PrevChapter => {
            let first = places.first().expect("non-empty");
            let prev = adjacent_chapter(&bible, first, -1).ok_or_else(|| anyhow!("Already at the first chapter"))?;
            places = vec![prev];
            0
        }
    };

    let language = &bible.info.language;
    let new_spans = places_to_spans(&places);
    let formatted = format_reference(&new_spans, language);
    let focus_label = place_label(&places[focus_index], language);
    Ok(SteppedPassage { reference: formatted, places, focus_index, focus_label })
}
