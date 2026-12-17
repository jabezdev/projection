use protocol::model::{Author, AuthorRole, Section, SectionKind};

use crate::chords::strip_inline;
use crate::draft::{non_empty, year_in, Draft};
use crate::from_text::draft_from_cleaned;
use crate::headings;
use crate::paste::{clean, Cleaned};

fn directive(line: &str) -> Option<(String, String)> {
    let inner = line.trim().strip_prefix('{')?.strip_suffix('}')?;
    let (name, value) = inner.split_once([':', ' ']).map_or((inner, ""), |(n, v)| (n, v));
    Some((name.trim().to_lowercase(), value.trim().to_string()))
}

fn section_name(directive: &str) -> Option<&'static str> {
    let name = directive.strip_prefix("start_of_").or_else(|| directive.strip_prefix("so")).unwrap_or("");
    Some(match name {
        "verse" | "v" => "Verse",
        "chorus" | "c" => "Chorus",
        "bridge" | "b" => "Bridge",
        "intro" => "Intro",
        "outro" => "Outro",
        "tag" => "Tag",
        "part" | "grid" | "tab" => "",
        _ => return None,
    })
}

pub fn parse(text: &str, fallback_title: &str) -> Draft {
    if !text.lines().any(|l| directive(l).is_some()) {
        return draft_from_cleaned(clean(text), fallback_title);
    }
    let mut cleaned = Cleaned::default();
    let mut sheet = String::new();
    let mut removed = 0;
    let mut open = false;
    let mut verses = 0;
    let mut tab = false;
    for raw in crate::text::normalize_newlines(text).split('\n') {
        let line = raw.trim_end();
        if line.trim_start().starts_with('#') {
            continue;
        }
        if let Some((name, value)) = directive(line) {
            match name.as_str() {
                "title" | "t" => cleaned.title = non_empty(&value),
                "artist" | "composer" | "lyricist" | "author" | "words" | "music" => {
                    let role = match name.as_str() { "composer" | "music" => Some(AuthorRole::Music), "lyricist" | "words" => Some(AuthorRole::Words), _ => None };
                    cleaned.credits.authors.extend(non_empty(&value).map(|name| Author { name, role }));
                }
                "copyright" => cleaned.credits.copyright = non_empty(&value),
                "ccli" | "ccli_song" | "ccli_number" => cleaned.credits.ccli = non_empty(&value),
                "year" => cleaned.credits.year = year_in(&value),
                "key" => cleaned.key = non_empty(&value),
                "comment" | "c" | "comment_italic" | "ci" | "comment_box" | "cb" => {
                    if let Some(heading) = headings::parse(&value, true) {
                        sheet.push_str(&format!("\n\n[{}]\n", headings::label(&heading)));
                    }
                }
                "chorus" => sheet.push_str(&format!("\n\n[{}]\n", if value.is_empty() { "Chorus" } else { &value })),
                "end_of_verse" | "eov" | "end_of_chorus" | "eoc" | "end_of_bridge" | "eob" | "end_of_part" | "eop" | "end_of_intro" | "end_of_outro" | "end_of_tag" => open = false,
                "start_of_tab" | "sot" | "start_of_grid" | "sog" => tab = true,
                "end_of_tab" | "eot" | "end_of_grid" | "eog" => tab = false,
                other => {
                    let alias = match other { "sov" => "start_of_verse", "soc" => "start_of_chorus", "sob" => "start_of_bridge", x => x };
                    if let Some(base) = section_name(alias) {
                        let label = if !value.is_empty() { value.clone() } else if base.is_empty() { "Verse".into() } else { base.to_string() };
                        let label = headings::parse(&label, true).map(|h| headings::label(&h)).unwrap_or(label);
                        let label = match (label.strip_prefix("Verse "), label == "Verse") {
                            (Some(number), _) => {
                                verses = verses.max(number.trim().parse().unwrap_or(0));
                                label
                            }
                            (None, true) => {
                                verses += 1;
                                format!("Verse {verses}")
                            }
                            _ => label,
                        };
                        sheet.push_str(&format!("\n\n[{label}]\n"));
                        open = true;
                    }
                }
            }
            continue;
        }
        if tab {
            continue;
        }
        let (stripped, count) = strip_inline(line);
        removed += usize::from(count > 0);
        let stripped = stripped.split_whitespace().collect::<Vec<_>>().join(" ");
        if stripped.is_empty() {
            sheet.push('\n');
        } else {
            if !open && !sheet.ends_with('\n') {
                sheet.push('\n');
            }
            sheet.push_str(&stripped);
            sheet.push('\n');
        }
    }
    if removed > 0 {
        cleaned.notes.push(format!("Chords were left out of {removed} line{}.", if removed == 1 { "" } else { "s" }));
    }
    cleaned.sheet = sheet.trim().to_string();
    let (sections, arrangement) = crate::sheet::parse(&cleaned.sheet);
    let title = cleaned.title.unwrap_or_else(|| fallback_title.to_string());
    Draft { title, credits: cleaned.credits, key: cleaned.key, sections, arrangement, notes: cleaned.notes }
}

fn directive_for(section: &Section) -> (&'static str, &'static str) {
    match section.kind {
        SectionKind::Chorus => ("start_of_chorus", "end_of_chorus"),
        SectionKind::Bridge => ("start_of_bridge", "end_of_bridge"),
        SectionKind::Verse => ("start_of_verse", "end_of_verse"),
        _ => ("start_of_part", "end_of_part"),
    }
}

pub fn write(song: &protocol::model::Song) -> String {
    let mut out = format!("{{title: {}}}\n", song.title);
    for author in &song.credits.authors {
        let tag = match author.role { Some(AuthorRole::Music) => "composer", Some(AuthorRole::Words) => "lyricist", _ => "artist" };
        out.push_str(&format!("{{{tag}: {}}}\n", author.name));
    }
    if let Some(key) = &song.key {
        out.push_str(&format!("{{key: {key}}}\n"));
    }
    if let Some(copyright) = &song.credits.copyright {
        out.push_str(&format!("{{copyright: {copyright}}}\n"));
    }
    if let Some(ccli) = &song.credits.ccli {
        out.push_str(&format!("{{ccli: {ccli}}}\n"));
    }
    let version = &song.current;
    let mut seen: Vec<&str> = Vec::new();
    for id in &version.arrangement {
        let Some(section) = version.section(id) else { continue };
        let label = crate::label_of(section);
        if section.kind == SectionKind::Chorus && seen.contains(&id.as_str()) {
            out.push_str(&format!("\n{{chorus: {label}}}\n"));
            continue;
        }
        seen.push(id);
        let (start, end) = directive_for(section);
        out.push_str(&format!("\n{{{start}: {label}}}\n{}\n{{{end}}}\n", section.slides().join("\n\n")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "{title: Amazing Grace}\n{artist: John Newton}\n{key: G}\n# comment\n{start_of_verse: Verse 1}\n[G]Amazing [C]grace how [G]sweet\nThat saved a wretch\n{end_of_verse}\n\n{start_of_chorus}\nMy chains are gone\n{end_of_chorus}\n\n{sov}\n'Twas grace\n{eov}\n{chorus}";

    #[test]
    fn directives_name_the_parts_and_chords_are_dropped() {
        let draft = parse(SAMPLE, "x");
        assert_eq!((draft.title.as_str(), draft.key.as_deref()), ("Amazing Grace", Some("G")));
        let codes: Vec<String> = draft.arrangement.iter().filter_map(|id| draft.sections.iter().find(|s| s.id == *id)).map(Section::code).collect();
        assert_eq!(codes, ["V1", "C", "V2", "C"]);
        assert_eq!(draft.sections[0].lyrics, "Amazing grace how sweet\nThat saved a wretch");
        assert_eq!(draft.notes, ["Chords were left out of 1 line."]);
        assert_eq!(draft.credits.authors[0].name, "John Newton");
    }

    #[test]
    fn a_file_without_directives_is_read_as_plain_text() {
        let draft = parse("Title: Hi\n\nVerse 1\nAm[G]en", "x");
        assert_eq!(draft.title, "Hi");
        assert_eq!(draft.sections[0].lyrics, "Amen");
    }

    #[test]
    fn export_then_import_keeps_the_words_and_order() {
        let draft = parse(SAMPLE, "x");
        let song = draft.into_song().unwrap();
        let again = parse(&write(&song), "x").into_song().unwrap();
        assert_eq!(again.title, song.title);
        let texts = |s: &protocol::model::Song| s.current.arrangement.iter().filter_map(|id| s.current.section(id)).map(|x| x.lyrics.clone()).collect::<Vec<_>>();
        assert_eq!(texts(&again), texts(&song));
    }
}
