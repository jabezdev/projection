use quick_xml::events::Event;
use quick_xml::Reader;

use protocol::model::Author;

use crate::draft::{non_empty, Draft};
use crate::parts::{build, part_from_code, Part};

fn lyrics_parts(lyrics: &str) -> (Vec<Part>, usize) {
    let mut parts: Vec<Part> = Vec::new();
    let mut chords = 0;
    for line in crate::text::normalize_newlines(lyrics).lines() {
        let trimmed = line.trim_end();
        if let Some(code) = trimmed.trim().strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            parts.push(part_from_code(code, String::new()));
        } else if trimmed.starts_with('.') {
            chords += 1;
        } else if trimmed.starts_with(';') {
        } else if let Some(last) = parts.last_mut() {
            let body = trimmed.strip_prefix(' ').unwrap_or(trimmed);
            let body = body.trim();
            if body == "---" || body == "||" {
                last.lyrics.push_str("\n\n");
            } else if !body.is_empty() {
                last.lyrics.push_str(body);
                last.lyrics.push('\n');
            } else if !last.lyrics.is_empty() && !last.lyrics.ends_with("\n\n") {
                last.lyrics.push('\n');
            }
        }
    }
    for part in &mut parts {
        part.lyrics = part.lyrics.trim().to_string();
        if let Some(name) = part.code.strip_prefix(|c: char| c.is_ascii_alphabetic()).filter(|_| part.number.is_none() && !part.code.chars().skip(1).all(|c| c.is_ascii_digit())) {
            part.name = non_empty(name);
        }
    }
    (parts, chords)
}

pub fn parse(xml: &str, fallback_title: &str) -> anyhow::Result<Draft> {
    let mut reader = Reader::from_str(xml);
    let mut stack: Vec<String> = Vec::new();
    let mut fields: Vec<(String, String)> = Vec::new();
    let mut seen_song = false;
    loop {
        match reader.read_event()? {
            Event::Start(e) => {
                let name = e.local_name().as_ref().to_string();
                seen_song |= name == "song";
                stack.push(name);
                fields.push((stack.last().cloned().unwrap_or_default(), String::new()));
            }
            Event::Text(t) => {
                if let Some(last) = fields.last_mut() {
                    last.1.push_str(&t.xml10_content());
                }
            }
            Event::CData(t) => {
                if let Some(last) = fields.last_mut() {
                    last.1.push_str(&t.xml10_content());
                }
            }
            Event::GeneralRef(r) => {
                if let Some(last) = fields.last_mut() {
                    if let Some(c) = r.resolve_char_ref()? {
                        last.1.push(c);
                    } else if let Some(v) = quick_xml::escape::resolve_predefined_entity(&r) {
                        last.1.push_str(v);
                    }
                }
            }
            Event::End(_) => {
                stack.pop();
            }
            Event::Eof => break,
            _ => {}
        }
    }
    anyhow::ensure!(seen_song, "not an OpenSong song (no <song> element)");
    let get = |name: &str| fields.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str()).unwrap_or("");
    let (parts, chords) = lyrics_parts(get("lyrics"));
    let order: Vec<String> = get("presentation").split_whitespace().map(str::to_string).collect();
    let (sections, arrangement) = build(parts, &order);
    let mut draft = Draft { title: non_empty(get("title")).unwrap_or_else(|| fallback_title.to_string()), sections, arrangement, ..Draft::default() };
    draft.credits.authors = get("author").split(['|', ',']).filter_map(non_empty).map(|name| Author { name, role: None }).collect();
    draft.credits.copyright = non_empty(get("copyright"));
    draft.credits.ccli = non_empty(get("ccli"));
    draft.key = non_empty(get("key"));
    if chords > 0 {
        draft.notes.push(format!("Chords were left out of {chords} line{}.", if chords == 1 { "" } else { "s" }));
    }
    Ok(draft)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SONG: &str = "<?xml version=\"1.0\"?><song><title>How Great</title><author>Chris Tomlin</author><copyright>2004</copyright><ccli>4348399</ccli><presentation>V1 C V2 C</presentation><lyrics>[V1]\n.G       C\n The splendor of a King\n clothed in majesty\n[C]\n How great is our God\n---\n Sing with me\n[V2]\n ;comment\n Second verse</lyrics></song>";

    #[test]
    fn markers_chords_and_order_are_read() {
        let draft = parse(SONG, "x").unwrap();
        assert_eq!((draft.title.as_str(), draft.credits.ccli.as_deref()), ("How Great", Some("4348399")));
        assert_eq!(draft.sections.len(), 3);
        assert_eq!(draft.arrangement.len(), 4);
        assert_eq!(draft.sections[0].lyrics, "The splendor of a King\nclothed in majesty");
        assert_eq!(draft.sections[1].slides(), ["How great is our God", "Sing with me"]);
        assert_eq!(draft.notes, ["Chords were left out of 1 line."]);
    }

    #[test]
    fn other_xml_is_refused() {
        assert!(parse("<html/>", "x").is_err());
    }
}
