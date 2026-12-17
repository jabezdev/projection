use protocol::model::{Author, SectionKind};

use crate::draft::{non_empty, year_in, Draft};
use crate::parts::{build, Part};

fn headline(name: &str) -> (SectionKind, Option<u32>, Option<String>) {
    match crate::headings::parse(name, true) {
        Some(h) if h.kind == SectionKind::Other => (SectionKind::Other, None, h.name),
        Some(h) => (h.kind, h.number, None),
        None => (SectionKind::Other, None, non_empty(name)),
    }
}

pub fn is_usr(text: &str) -> bool {
    text.lines().take(12).any(|l| l.trim().eq_ignore_ascii_case("[File]") || l.trim().starts_with("[S A"))
}

pub fn parse_usr(text: &str, fallback_title: &str) -> Draft {
    let mut title = None;
    let mut draft = Draft::default();
    let (mut fields, mut words, mut order) = (Vec::new(), Vec::new(), Vec::new());
    for line in crate::text::normalize_newlines(text).lines() {
        let line = line.trim();
        if let Some(number) = line.strip_prefix("[S A").and_then(|r| r.strip_suffix(']')) {
            draft.credits.ccli = non_empty(number);
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let value = value.trim();
        match key.trim().to_lowercase().as_str() {
            "title" => title = non_empty(value),
            "author" => draft.credits.authors = value.split(['|', '/']).filter_map(non_empty).map(|name| Author { name, role: None }).collect(),
            "copyright" => {
                draft.credits.year = year_in(value);
                draft.credits.copyright = non_empty(value);
            }
            "songid" | "ccli" => draft.credits.ccli = draft.credits.ccli.take().or_else(|| non_empty(value)),
            "key" => draft.key = non_empty(value),
            "fields" => fields = value.split("/t").map(|f| f.trim().to_string()).collect::<Vec<_>>(),
            "words" => words = value.split("/t").map(|w| w.split("/n").map(str::trim).collect::<Vec<_>>().join("\n")).collect::<Vec<_>>(),
            "verseorder" => order = value.split("/t").map(|o| o.trim().to_string()).filter(|o| !o.is_empty()).collect::<Vec<_>>(),
            _ => {}
        }
    }
    let parts: Vec<Part> = fields
        .iter()
        .zip(words)
        .map(|(name, lyrics)| {
            let (kind, number, label) = headline(name);
            Part { code: name.to_lowercase(), kind, number, name: label, lyrics }
        })
        .collect();
    let (sections, arrangement) = build(parts, &order.iter().map(|o| o.to_lowercase()).collect::<Vec<_>>());
    draft.title = title.unwrap_or_else(|| fallback_title.to_string());
    draft.sections = sections;
    draft.arrangement = arrangement;
    draft
}

#[cfg(test)]
mod tests {
    use super::*;

    const USR: &str = "[File]\nType=SongSelect Import File\nVersion=3\n[S A22025]\nTitle=Amazing Grace\nAuthor=John Newton | Edwin Excell\nCopyright=1779 Public Domain\nAdmin=Foo\nKey=G\nFields=Verse 1/tChorus/tVerse 2\nWords=Amazing grace/nHow sweet/tMy chains are gone/t'Twas grace/nthat taught\nVerseOrder=Verse 1/tChorus/tVerse 2/tChorus\n";

    #[test]
    fn a_usr_file_gives_parts_credits_and_order() {
        assert!(is_usr(USR));
        let draft = parse_usr(USR, "file");
        assert_eq!((draft.title.as_str(), draft.credits.ccli.as_deref(), draft.key.as_deref()), ("Amazing Grace", Some("22025"), Some("G")));
        let codes: Vec<String> = draft.arrangement.iter().filter_map(|id| draft.sections.iter().find(|s| s.id == *id)).map(|s| s.code()).collect();
        assert_eq!(codes, ["V1", "C1", "V2", "C1"]);
        assert_eq!(draft.sections[2].lyrics, "'Twas grace\nthat taught");
        assert_eq!(draft.credits.authors.len(), 2);
    }
}
