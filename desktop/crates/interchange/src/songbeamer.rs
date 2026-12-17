use protocol::model::{Author, SectionKind};

use crate::draft::{non_empty, Draft};
use crate::headings;
use crate::parts::{build, Part};

pub fn is_sng(text: &str) -> bool {
    text.lines().take(10).any(|l| l.starts_with("#Title=") || l.starts_with("#LangCount="))
}

pub fn parse(text: &str, fallback_title: &str) -> Draft {
    let mut draft = Draft::default();
    let mut title = None;
    let mut order: Vec<String> = Vec::new();
    let mut slides: Vec<Vec<String>> = vec![Vec::new()];
    for line in crate::text::normalize_newlines(text).lines() {
        let line = line.trim();
        if let Some(meta) = line.strip_prefix('#').filter(|_| slides.len() == 1 && slides[0].is_empty()) {
            let Some((key, value)) = meta.split_once('=') else { continue };
            match key.to_lowercase().as_str() {
                "title" => title = non_empty(value),
                "author" | "melody" => draft.credits.authors.extend(non_empty(value).map(|name| Author { name, role: None })),
                "(c)" => draft.credits.copyright = non_empty(value),
                "ccli" | "cclisongid" => draft.credits.ccli = non_empty(value),
                "key" => draft.key = non_empty(value),
                "verseorder" => order = value.split(',').map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).collect(),
                _ => {}
            }
        } else if line == "---" {
            slides.push(Vec::new());
        } else if line == "--" {
        } else if !line.is_empty() || !slides.last().is_some_and(Vec::is_empty) {
            slides.last_mut().expect("slides is never empty").push(line.to_string());
        }
    }
    let mut parts: Vec<Part> = Vec::new();
    for slide in slides.iter().filter(|s| s.iter().any(|l| !l.is_empty())) {
        match headings::parse(&slide[0], false) {
            Some(h) => parts.push(Part { code: headings::label(&h).to_lowercase(), kind: h.kind, number: h.number, name: h.name, lyrics: slide[1..].join("\n").trim().to_string() }),
            None => match parts.last_mut() {
                Some(last) => last.lyrics = format!("{}\n\n{}", last.lyrics, slide.join("\n").trim()),
                None => parts.push(Part { code: "verse 1".into(), kind: SectionKind::Verse, number: Some(1), name: None, lyrics: slide.join("\n").trim().to_string() }),
            },
        }
    }
    let order: Vec<String> = order.iter().filter_map(|o| headings::parse(o, false)).map(|h| headings::label(&h).to_lowercase()).collect();
    let (sections, arrangement) = build(parts, &order);
    draft.title = title.unwrap_or_else(|| fallback_title.to_string());
    draft.sections = sections;
    draft.arrangement = arrangement;
    draft
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slides_with_a_first_line_name_become_parts() {
        let text = "#LangCount=1\n#Title=Grace\n#Author=Newton\n#Key=G\n#VerseOrder=Verse 1,Chorus,Verse 1\n---\nVerse 1\nAmazing grace\nhow sweet\n---\nChorus\nSing\n";
        assert!(is_sng(text));
        let draft = parse(text, "file");
        assert_eq!((draft.title.as_str(), draft.key.as_deref()), ("Grace", Some("G")));
        assert_eq!(draft.sections.len(), 2);
        assert_eq!(draft.arrangement.len(), 3);
    }
}
