use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;
use rusqlite::Connection;

use protocol::model::Author;

use crate::draft::{non_empty, Draft};
use crate::from_text::plain_text;
use crate::parts::{build, part_from_code, Part};
use crate::sqlite_util::{has_table, open, text_of};

pub fn is_openlp(connection: &Connection) -> bool {
    has_table(connection, "songs") && has_table(connection, "authors_songs")
}

fn strip_tags(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let tag = rest[open + 1..].find('}').map(|c| &rest[open + 1..open + 1 + c]);
        match tag {
            Some(t) if !t.is_empty() && t.trim_start_matches('/').chars().all(|c| c.is_ascii_lowercase()) && t.trim_start_matches('/').len() <= 3 => {
                out.push_str(&rest[..open]);
                if t == "br" {
                    out.push('\n');
                }
                rest = &rest[open + t.len() + 2..];
            }
            _ => {
                out.push_str(&rest[..=open]);
                rest = &rest[open + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn verses(xml: &str) -> Vec<Part> {
    let mut reader = Reader::from_str(xml);
    let mut parts: Vec<Part> = Vec::new();
    let mut open = false;
    let mut text = String::new();
    let mut code = String::new();
    while let Ok(event) = reader.read_event() {
        match event {
            Event::Start(e) if e.local_name().as_ref() == "verse" => {
                let get = |n: &str| e.try_get_attribute(n).ok().flatten().and_then(|a| a.normalized_value(quick_xml::XmlVersion::Implicit1_0).ok().map(|v| v.into_owned())).unwrap_or_default();
                code = format!("{}{}", get("type"), get("label"));
                open = true;
                text.clear();
            }
            Event::Text(t) if open => text.push_str(&t.xml10_content()),
            Event::CData(t) if open => text.push_str(&t.xml10_content()),
            Event::GeneralRef(r) if open => {
                if let Some(v) = quick_xml::escape::resolve_predefined_entity(&r) {
                    text.push_str(v);
                } else if let Ok(Some(c)) = r.resolve_char_ref() {
                    text.push(c);
                }
            }
            Event::End(e) if e.local_name().as_ref() == "verse" => {
                let lyrics = strip_tags(&text).split("[---]").map(|slide| slide.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n\n");
                parts.push(part_from_code(&code, lyrics));
                open = false;
            }
            Event::Eof => break,
            _ => {}
        }
    }
    parts
}

pub fn read(path: &Path) -> anyhow::Result<Vec<anyhow::Result<Draft>>> {
    let connection = open(path)?;
    anyhow::ensure!(is_openlp(&connection), "this database is not an OpenLP song library");
    let mut songs = connection.prepare("SELECT id, title, lyrics, verse_order, copyright, ccli_number FROM songs ORDER BY id")?;
    let mut authors = connection.prepare("SELECT a.display_name FROM authors a JOIN authors_songs x ON x.author_id = a.id WHERE x.song_id = ?1")?;
    let rows = songs.query_map([], |row| Ok((row.get::<_, i64>(0)?, text_of(row.get_ref(1)?), text_of(row.get_ref(2)?), text_of(row.get_ref(3)?), text_of(row.get_ref(4)?), text_of(row.get_ref(5)?))))?;
    let mut out = Vec::new();
    for row in rows {
        let (id, title, lyrics, order, copyright, ccli) = row?;
        let mut draft = if lyrics.trim_start().starts_with('<') {
            let order: Vec<String> = order.split_whitespace().map(str::to_lowercase).collect();
            let (sections, arrangement) = build(verses(&lyrics), &order);
            Draft { sections, arrangement, ..Draft::default() }
        } else {
            plain_text(&lyrics, &title)
        };
        draft.title = non_empty(&title).unwrap_or_else(|| "Untitled".into());
        draft.credits.copyright = non_empty(&copyright);
        draft.credits.ccli = non_empty(&ccli);
        let names = authors.query_map([id], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        draft.credits.authors = names.into_iter().filter_map(|n| non_empty(&n)).map(|name| Author { name, role: None }).collect();
        out.push(Ok(draft));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sqlite_util::temp_db;

    #[test]
    fn songs_authors_and_verse_order_are_read() {
        let lyrics = r#"<?xml version="1.0" encoding="UTF-8"?><song version="1.0"><lyrics><verse type="v" label="1">Amazing {st}grace{/st}[---]second slide</verse><verse type="c" label="1">My chains{br}are gone</verse></lyrics></song>"#;
        let path = temp_db(&format!(
            "CREATE TABLE songs (id INTEGER PRIMARY KEY, title TEXT, lyrics TEXT, verse_order TEXT, copyright TEXT, ccli_number TEXT);
             CREATE TABLE authors (id INTEGER PRIMARY KEY, display_name TEXT);
             CREATE TABLE authors_songs (author_id INTEGER, song_id INTEGER);
             INSERT INTO songs VALUES (1, 'Grace', '{lyrics}', 'v1 c1 v1', 'PD', '123');
             INSERT INTO authors VALUES (1, 'John Newton');
             INSERT INTO authors_songs VALUES (1, 1);"
        ));
        let drafts = read(&path).unwrap();
        let draft = drafts.into_iter().next().unwrap().unwrap();
        assert_eq!((draft.title.as_str(), draft.credits.ccli.as_deref(), draft.credits.authors[0].name.as_str()), ("Grace", Some("123"), "John Newton"));
        assert_eq!(draft.sections[0].slides(), ["Amazing grace", "second slide"]);
        assert_eq!(draft.sections[1].lyrics, "My chains\nare gone");
        assert_eq!(draft.arrangement.len(), 3);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn another_database_is_refused() {
        let path = temp_db("CREATE TABLE other (x)");
        assert!(read(&path).is_err());
        std::fs::remove_file(path).unwrap();
        assert!(read(Path::new("/no/such/file")).is_err());
    }
}
