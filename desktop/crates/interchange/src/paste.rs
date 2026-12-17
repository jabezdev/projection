use protocol::model::{Author, Credits};

use crate::chords::{is_chord_line, is_tab_line, strip_inline};
use crate::draft::{non_empty, year_in};
use crate::headings::{self, Heading};
use crate::text::normalize_newlines;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cleaned {
    pub title: Option<String>,
    pub key: Option<String>,
    pub credits: Credits,
    pub sheet: String,
    pub notes: Vec<String>,
}

enum Item {
    Heading(Heading),
    Para(Vec<String>),
}

const FIELDS: [&str; 9] = ["title", "key", "author", "authors", "artist", "copyright", "ccli", "composer", "words"];

fn field(line: &str) -> Option<(String, String)> {
    let (name, value) = line.split_once(':').or_else(|| line.split_once('='))?;
    let name = name.trim().trim_start_matches('#').trim().to_lowercase();
    let value = value.trim();
    (FIELDS.contains(&name.as_str()) && !value.is_empty()).then(|| (name, value.to_string()))
}

fn footer_start(lines: &[String]) -> Option<usize> {
    let at = lines.iter().rposition(|l| l.trim().to_lowercase().starts_with("ccli song"))?;
    let mut start = at;
    while start > 0 && !lines[start - 1].trim().is_empty() {
        start -= 1;
    }
    Some(start)
}

fn copyright_text(line: &str) -> Option<String> {
    let trimmed = line.trim();
    let lower = trimmed.to_lowercase();
    let rest = ["\u{a9}", "(c)", "copyright"].iter().find(|p| lower.starts_with(**p)).map(|p| trimmed[p.len()..].trim().to_string())?;
    Some(rest)
}

fn read_footer(lines: &[String], credits: &mut Credits) {
    for line in lines {
        let lower = line.trim().to_lowercase();
        if let Some(rest) = lower.strip_prefix("ccli song") {
            credits.ccli = non_empty(rest.trim_start_matches([' ', '#']));
        } else if lower.starts_with("ccli license") || lower.starts_with("for use solely") || lower.contains("www.ccli.com") || lower.starts_with("all rights reserved") {
        } else if let Some(copyright) = copyright_text(line) {
            credits.year = credits.year.or_else(|| year_in(&copyright));
            credits.copyright = non_empty(&copyright);
        } else if credits.authors.is_empty() && !lower.is_empty() {
            credits.authors = line.split('|').filter_map(|name| non_empty(name)).map(|name| Author { name, role: None }).collect();
        }
    }
}

fn paragraphs(lines: &[String], removed: &mut usize) -> Vec<Item> {
    let mut items = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let flush = |current: &mut Vec<String>, items: &mut Vec<Item>| {
        if !current.is_empty() {
            items.push(Item::Para(std::mem::take(current)));
        }
    };
    for raw in lines {
        let line = raw.trim();
        if line.is_empty() {
            flush(&mut current, &mut items);
        } else if is_tab_line(line) || (is_chord_line(line) && headings::parse(line, false).is_none()) {
            *removed += 1;
        } else if let Some(heading) = headings::parse(line, false).filter(|_| !line.contains("  ") || line.starts_with('[')) {
            flush(&mut current, &mut items);
            items.push(Item::Heading(heading));
        } else {
            let (clean, count) = strip_inline(line);
            *removed += usize::from(count > 0);
            let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
            if !clean.is_empty() {
                current.push(clean);
            }
        }
    }
    flush(&mut current, &mut items);
    items
}

fn stanza_numbers(items: &mut [Item]) {
    let numbered = |p: &Vec<String>| p.first().and_then(|l| l.split_once(['.', ')'])).is_some_and(|(n, rest)| n.chars().all(|c| c.is_ascii_digit()) && !n.is_empty() && rest.starts_with(' '));
    let count = items.iter().filter(|i| matches!(i, Item::Para(p) if numbered(p))).count();
    if count < 2 {
        return;
    }
    for item in items.iter_mut() {
        let Item::Para(lines) = item else { continue };
        if !numbered(lines) {
            continue;
        }
        let (n, rest) = lines[0].split_once(['.', ')']).map(|(n, r)| (n.to_string(), r.trim().to_string())).unwrap_or_default();
        lines[0] = rest;
        lines.insert(0, format!("\u{0}{n}"));
    }
}

fn label_with(heading: &Heading, number: Option<u32>) -> String {
    headings::label(&Heading { number, ..heading.clone() })
}

struct Block {
    label: Option<String>,
    text: String,
}

fn place(blocks: &mut Vec<Block>, heading: Option<Heading>, text: String) {
    let Some(mut heading) = heading else {
        blocks.push(Block { label: None, text });
        return;
    };
    let repeat = heading.repeat;
    heading.repeat = 1;
    let label = headings::label(&heading);
    let same = |b: &&Block| b.label.as_deref() == Some(label.as_str());
    if text.is_empty() || blocks.iter().filter(same).any(|b| b.text == text) {
        blocks.push(Block { label: Some(label), text: String::new() });
    } else if blocks.iter().any(|b| same(&b) && !b.text.is_empty()) && blocks.last().is_some_and(|b| same(&b)) {
        let last = blocks.last_mut().expect("checked above");
        last.text = format!("{}\n\n{text}", last.text);
    } else {
        if blocks.iter().any(|b| same(&b) && !b.text.is_empty()) {
            let mut number = heading.number.unwrap_or(1) + 1;
            while blocks.iter().any(|b| b.label == Some(label_with(&heading, Some(number)))) {
                number += 1;
            }
            heading.number = Some(number);
        }
        blocks.push(Block { label: Some(headings::label(&heading)), text });
    }
    for _ in 1..repeat {
        blocks.push(Block { label: Some(headings::label(&heading)), text: String::new() });
    }
}

fn blocks(items: Vec<Item>) -> Vec<Block> {
    let any_heading = items.iter().any(|i| matches!(i, Item::Heading(_))) || items.iter().any(|i| matches!(i, Item::Para(p) if p[0].starts_with('\u{0}')));
    let mut blocks: Vec<Block> = Vec::new();
    let mut pending: Option<Heading> = None;
    let mut verse = 0;
    for item in items {
        match item {
            Item::Heading(heading) => {
                if let Some(previous) = pending.replace(heading) {
                    place(&mut blocks, Some(previous), String::new());
                }
            }
            Item::Para(mut lines) => {
                let numbered = lines[0].strip_prefix('\u{0}').and_then(|n| n.parse::<u32>().ok());
                if numbered.is_some() {
                    lines.remove(0);
                }
                let text = lines.join("\n");
                let verse_of = |number| Heading { kind: protocol::model::SectionKind::Verse, number: Some(number), name: None, repeat: 1 };
                let heading = match (pending.take(), numbered) {
                    (Some(h), _) => Some(h),
                    (None, Some(n)) => Some(verse_of(n)),
                    (None, None) if any_heading => {
                        verse += 1;
                        while blocks.iter().any(|b| b.label == Some(format!("Verse {verse}"))) {
                            verse += 1;
                        }
                        Some(verse_of(verse))
                    }
                    (None, None) => None,
                };
                place(&mut blocks, heading, text);
            }
        }
    }
    if let Some(last) = pending {
        place(&mut blocks, Some(last), String::new());
    }
    blocks
}

fn render(blocks: &[Block]) -> String {
    let mut out: Vec<String> = Vec::new();
    for block in blocks {
        match (&block.label, block.text.is_empty()) {
            (Some(label), true) => out.push(format!("[{label}]")),
            (Some(label), false) => out.push(format!("[{label}]\n{}", block.text)),
            (None, _) => out.push(block.text.clone()),
        }
    }
    out.join("\n\n")
}

pub fn clean(text: &str) -> Cleaned {
    let text = normalize_newlines(text).replace('\t', " ");
    let mut lines: Vec<String> = text.split('\n').map(|l| l.trim_end().to_string()).collect();
    let mut result = Cleaned::default();
    while lines.first().is_some_and(|l| l.trim().is_empty()) {
        lines.remove(0);
    }
    while let Some((name, value)) = lines.first().and_then(|l| field(l)) {
        lines.remove(0);
        match name.as_str() {
            "title" => result.title = Some(value),
            "key" => result.key = Some(value),
            "ccli" => result.credits.ccli = non_empty(&value),
            "copyright" => result.credits.copyright = Some(value),
            _ => result.credits.authors.extend(value.split(['|', ',']).filter_map(|n| non_empty(n)).map(|name| Author { name, role: None })),
        }
    }
    let mut footer = false;
    if let Some(start) = footer_start(&lines) {
        read_footer(&lines[start..], &mut result.credits);
        lines.truncate(start);
        footer = true;
    } else if let Some(at) = lines.iter().rposition(|l| !l.trim().is_empty()).filter(|at| copyright_text(&lines[*at]).is_some()) {
        read_footer(&lines[at..=at], &mut result.credits);
        lines.truncate(at);
    }
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    let first = lines.iter().position(|l| !l.trim().is_empty());
    if let (None, Some(first)) = (&result.title, first) {
        let line = lines[first].trim();
        let next = lines.iter().skip(first + 1).find(|l| !l.trim().is_empty());
        let single = lines.get(first + 1).is_none_or(|l| l.trim().is_empty());
        let heads_a_song = next.is_some_and(|l| headings::parse(l.trim(), false).is_some()) || footer;
        if single && heads_a_song && headings::parse(line, false).is_none() && !is_chord_line(line) && line.chars().count() <= 70 {
            result.title = Some(line.to_string());
            lines.remove(first);
        }
    }
    let mut removed = 0;
    let mut items = paragraphs(&lines, &mut removed);
    stanza_numbers(&mut items);
    result.sheet = render(&blocks(items));
    if removed > 0 {
        result.notes.push(format!("Removed {removed} chord line{}.", if removed == 1 { "" } else { "s" }));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const SONGSELECT: &str = "Amazing Grace\n\nVerse 1\nAmazing grace how sweet the sound\nThat saved a wretch like me\n\nChorus\nMy chains are gone\n\nVerse 2\n'Twas grace that taught\n\nCCLI Song # 22025\nJohn Newton | Edwin Excell\n\u{a9} 1779 Public Domain\nFor use solely with the SongSelect\u{ae} Terms of Use. All rights reserved. www.ccli.com\nCCLI License # 123456";

    #[test]
    fn songselect_text_gives_title_credits_and_a_sheet() {
        let cleaned = clean(SONGSELECT);
        assert_eq!(cleaned.title.as_deref(), Some("Amazing Grace"));
        assert_eq!(cleaned.credits.ccli.as_deref(), Some("22025"));
        assert_eq!(cleaned.credits.authors.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["John Newton", "Edwin Excell"]);
        assert_eq!((cleaned.credits.copyright.as_deref(), cleaned.credits.year), (Some("1779 Public Domain"), Some(1779)));
        assert!(cleaned.sheet.starts_with("[Verse 1]\nAmazing grace"));
        assert!(cleaned.sheet.contains("[Chorus]\nMy chains are gone"));
        assert!(!cleaned.sheet.contains("CCLI"));
    }

    #[test]
    fn chords_are_removed_and_counted() {
        let cleaned = clean("Verse 1\nG       D\nAmazing grace\nAm[G]azing [D]grace\n\nChorus\nC   G\nSing it");
        assert_eq!(cleaned.sheet, "[Verse 1]\nAmazing grace\nAmazing grace\n\n[Chorus]\nSing it");
        assert_eq!(cleaned.notes, ["Removed 3 chord lines."]);
    }

    #[test]
    fn repeats_and_numbered_stanzas_become_headings() {
        let cleaned = clean("Verse 1\nOne\n\nChorus x2\nSing\n\nVerse 2\nTwo");
        assert_eq!(cleaned.sheet, "[Verse 1]\nOne\n\n[Chorus]\nSing\n\n[Chorus]\n\n[Verse 2]\nTwo");
        let numbered = clean("1. First line\nmore\n\n2. Second\nmore");
        assert_eq!(numbered.sheet, "[Verse 1]\nFirst line\nmore\n\n[Verse 2]\nSecond\nmore");
    }

    #[test]
    fn plain_paragraphs_stay_unlabelled_for_the_editor_to_guess() {
        let cleaned = clean("One\nfirst\n\nSing\nloud\n\nTwo\nfirst");
        assert_eq!(cleaned.sheet, "One\nfirst\n\nSing\nloud\n\nTwo\nfirst");
        assert_eq!(cleaned.title, None);
    }

    #[test]
    fn unlabelled_paragraphs_between_headings_become_verses() {
        let cleaned = clean("Chorus\nSing\n\nSecond verse words\n\nChorus");
        assert_eq!(cleaned.sheet, "[Chorus]\nSing\n\n[Verse 1]\nSecond verse words\n\n[Chorus]");
    }

    #[test]
    fn field_lines_at_the_top_fill_the_credits() {
        let cleaned = clean("Title: How Great\nKey: G\nAuthor: Chris Tomlin, Ed Cash\n\nVerse 1\nThe splendor");
        assert_eq!((cleaned.title.as_deref(), cleaned.key.as_deref()), (Some("How Great"), Some("G")));
        assert_eq!(cleaned.credits.authors.len(), 2);
    }
}
