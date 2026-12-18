use anyhow::Result;
use quick_xml::events::Event;
use quick_xml::Reader;

use super::xml::{attribute, local};
use super::Parsed;
use crate::bible::Verse;
use crate::books::by_osis;
use crate::red_letter::clean_with_red_letter;

const SKIPPED: &[&str] = &["note", "title", "rdg", "header", "reference", "milestone"];

fn locate(id: &str) -> Option<(u8, u16, u16)> {
    let first = id.split_whitespace().next()?;
    let mut parts = first.split('.');
    let book = by_osis(parts.next()?)?;
    let chapter = parts.next()?.parse().ok()?;
    let verse = parts.next()?.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok()?;
    Some((book, chapter, verse))
}

fn is_jesus(who: Option<String>) -> bool {
    who.is_some_and(|w| w.eq_ignore_ascii_case("Jesus"))
}

pub(super) fn parse(text: &str) -> Result<Parsed> {
    let mut reader = Reader::from_str(text);
    let mut parsed = Parsed { name: None, abbreviation: None, language: None, verses: Vec::new() };
    let mut current: Option<(u8, u16, u16)> = None;
    let mut segments: Vec<(String, bool)> = Vec::new();
    let mut skip = 0usize;
    let mut in_work_title = false;
    let mut in_header = false;
    let mut jesus_depth = 0usize;
    let mut q_stack: Vec<bool> = Vec::new();
    let mut jesus_milestone: Option<String> = None;

    let push_text = |segments: &mut Vec<(String, bool)>, text: &str, red: bool| {
        if let Some((last, last_red)) = segments.last_mut() {
            if *last_red == red {
                last.push_str(text);
                return;
            }
        }
        segments.push((text.to_string(), red));
    };

    let flush = |current: &mut Option<(u8, u16, u16)>, segments: &mut Vec<(String, bool)>, verses: &mut Vec<Verse>| {
        if let Some((book, chapter, verse)) = current.take() {
            let (text, red_letter) = clean_with_red_letter(segments);
            if !text.is_empty() {
                verses.push(Verse { book, chapter, verse, text, red_letter });
            }
        }
        segments.clear();
    };

    loop {
        let in_jesus = jesus_depth > 0 || jesus_milestone.is_some();
        match reader.read_event()? {
            Event::Start(e) => {
                let name = local(&e);
                match name.as_str() {
                    "osisText" => {
                        parsed.language = attribute(&e, "xml:lang");
                        if parsed.abbreviation.is_none() {
                            parsed.abbreviation = attribute(&e, "osisIDWork");
                        }
                    }
                    "header" => in_header = true,
                    "title" if in_header && parsed.name.is_none() => in_work_title = true,
                    "verse" => {
                        flush(&mut current, &mut segments, &mut parsed.verses);
                        current = attribute(&e, "osisID").and_then(|id| locate(&id));
                    }
                    "q" => {
                        let red = is_jesus(attribute(&e, "who"));
                        q_stack.push(red);
                        if red {
                            jesus_depth += 1;
                        }
                    }
                    n if SKIPPED.contains(&n) && !in_header => skip += 1,
                    _ => {}
                }
            }
            Event::Empty(e) => {
                let name = local(&e);
                if name == "verse" {
                    if attribute(&e, "eID").is_some() {
                        flush(&mut current, &mut segments, &mut parsed.verses);
                    } else if let Some(id) = attribute(&e, "osisID") {
                        flush(&mut current, &mut segments, &mut parsed.verses);
                        current = locate(&id);
                    }
                } else if name == "q" {
                    if let Some(eid) = attribute(&e, "eID") {
                        if jesus_milestone.as_deref() == Some(eid.as_str()) {
                            jesus_milestone = None;
                        }
                    } else if is_jesus(attribute(&e, "who")) {
                        if let Some(sid) = attribute(&e, "sID") {
                            jesus_milestone = Some(sid);
                        }
                    }
                } else if name == "lb" || name == "l" {
                    push_text(&mut segments, " ", in_jesus);
                }
            }
            Event::Text(t) => {
                let content = t.xml10_content();
                if in_work_title {
                    parsed.name = Some(content.trim().to_string());
                } else if skip == 0 && current.is_some() {
                    push_text(&mut segments, &content, in_jesus);
                }
            }
            Event::GeneralRef(r) if skip == 0 && current.is_some() => {
                if let Some(c) = r.resolve_char_ref()? {
                    let mut buf = [0u8; 4];
                    push_text(&mut segments, c.encode_utf8(&mut buf), in_jesus);
                } else if let Some(value) = quick_xml::escape::resolve_predefined_entity(&r) {
                    push_text(&mut segments, value, in_jesus);
                }
            }
            Event::End(e) => {
                let name = e.local_name().as_ref().to_string();
                match name.as_str() {
                    "header" => in_header = false,
                    "title" if in_work_title => in_work_title = false,
                    "verse" => flush(&mut current, &mut segments, &mut parsed.verses),
                    "chapter" | "div" | "osisText" => flush(&mut current, &mut segments, &mut parsed.verses),
                    "q" => {
                        if q_stack.pop() == Some(true) {
                            jesus_depth = jesus_depth.saturating_sub(1);
                        }
                    }
                    n if SKIPPED.contains(&n) && !in_header && skip > 0 => skip -= 1,
                    "p" | "l" | "lg" => push_text(&mut segments, " ", in_jesus),
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    flush(&mut current, &mut segments, &mut parsed.verses);
    Ok(parsed)
}
