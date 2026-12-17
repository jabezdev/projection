use std::collections::HashSet;
use std::io::{Seek, Write};

use protocol::model::{AuthorRole, Song};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    OpenLyrics,
    ChordPro,
    Text,
}

impl Format {
    pub fn parse(name: &str) -> Option<Format> {
        match name {
            "openlyrics" => Some(Format::OpenLyrics),
            "chordpro" => Some(Format::ChordPro),
            "text" => Some(Format::Text),
            _ => None,
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Format::OpenLyrics => "xml",
            Format::ChordPro => "cho",
            Format::Text => "txt",
        }
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn names(song: &Song) -> Vec<String> {
    let mut used: Vec<String> = Vec::new();
    song.current
        .sections
        .iter()
        .enumerate()
        .map(|(index, section)| {
            let letter = match section.kind {
                protocol::model::SectionKind::Verse => 'v',
                protocol::model::SectionKind::Chorus => 'c',
                protocol::model::SectionKind::PreChorus => 'p',
                protocol::model::SectionKind::Bridge => 'b',
                protocol::model::SectionKind::Outro => 'e',
                protocol::model::SectionKind::Intro => 'i',
                _ => 'o',
            };
            let mut number = section.number.unwrap_or(index as u32 + 1);
            while used.contains(&format!("{letter}{number}")) {
                number += 1;
            }
            let name = format!("{letter}{number}");
            used.push(name.clone());
            name
        })
        .collect()
}

pub fn openlyrics(song: &Song) -> String {
    let version = &song.current;
    let names = names(song);
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<song xmlns=\"http://openlyrics.info/namespace/2009/song\" version=\"0.9\" createdIn=\"PALTO\">\n  <properties>\n");
    out.push_str(&format!("    <titles><title>{}</title></titles>\n", escape(&song.title)));
    let order: Vec<&str> = version.arrangement.iter().filter_map(|id| version.sections.iter().position(|s| s.id == *id)).map(|i| names[i].as_str()).collect();
    out.push_str(&format!("    <verseOrder>{}</verseOrder>\n", order.join(" ")));
    let credits = &song.credits;
    if let Some(copyright) = &credits.copyright {
        out.push_str(&format!("    <copyright>{}</copyright>\n", escape(copyright)));
    }
    if let Some(ccli) = &credits.ccli {
        out.push_str(&format!("    <ccliNo>{}</ccliNo>\n", escape(ccli)));
    }
    if let Some(publisher) = &credits.publisher {
        out.push_str(&format!("    <publisher>{}</publisher>\n", escape(publisher)));
    }
    if let Some(year) = credits.year {
        out.push_str(&format!("    <released>{year}</released>\n"));
    }
    if !credits.authors.is_empty() {
        out.push_str("    <authors>");
        for author in &credits.authors {
            let kind = match author.role { Some(AuthorRole::Words) => " type=\"words\"", Some(AuthorRole::Music) => " type=\"music\"", Some(AuthorRole::Translation) => " type=\"translation\"", None => "" };
            out.push_str(&format!("<author{kind}>{}</author>", escape(&author.name)));
        }
        out.push_str("</authors>\n");
    }
    if let Some(key) = &song.key {
        out.push_str(&format!("    <key>{}</key>\n", escape(key)));
    }
    out.push_str("  </properties>\n  <lyrics>\n");
    for (section, name) in version.sections.iter().zip(&names) {
        out.push_str(&format!("    <verse name=\"{name}\">\n"));
        for slide in section.slides() {
            out.push_str(&format!("      <lines>{}</lines>\n", slide.split('\n').map(escape).collect::<Vec<_>>().join("<br/>")));
        }
        out.push_str("    </verse>\n");
    }
    out.push_str("  </lyrics>\n</song>\n");
    out
}

pub fn text(song: &Song) -> String {
    let mut out = format!("Title: {}\n", song.title);
    if !song.credits.authors.is_empty() {
        out.push_str(&format!("Author: {}\n", song.credits.authors.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(" | ")));
    }
    if let Some(key) = &song.key {
        out.push_str(&format!("Key: {key}\n"));
    }
    if let Some(copyright) = &song.credits.copyright {
        out.push_str(&format!("Copyright: {copyright}\n"));
    }
    if let Some(ccli) = &song.credits.ccli {
        out.push_str(&format!("CCLI: {ccli}\n"));
    }
    out.push('\n');
    out.push_str(&crate::sheet::to_sheet(&song.current.sections, &song.current.arrangement));
    out.push('\n');
    out
}

pub fn render(song: &Song, format: Format) -> String {
    match format {
        Format::OpenLyrics => openlyrics(song),
        Format::ChordPro => crate::chordpro::write(song),
        Format::Text => text(song),
    }
}

pub fn safe_name(title: &str) -> String {
    let name: String = title.chars().map(|c| if c.is_alphanumeric() || " ._-()'".contains(c) { c } else { '_' }).collect();
    let name = name.trim().trim_start_matches('.').to_string();
    if name.is_empty() { "Song".into() } else { name.chars().take(80).collect() }
}

pub fn unique_name(taken: &mut HashSet<String>, title: &str, extension: &str) -> String {
    let stem = safe_name(title);
    for attempt in 1.. {
        let name = if attempt == 1 { format!("{stem}.{extension}") } else { format!("{stem} ({attempt}).{extension}") };
        if taken.insert(name.to_lowercase()) {
            return name;
        }
    }
    unreachable!("the loop returns")
}

pub fn write_zip(songs: &[Song], format: Format, out: impl Write + Seek) -> anyhow::Result<()> {
    let mut zip = zip::ZipWriter::new(out);
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut taken = HashSet::new();
    for song in songs {
        zip.start_file(unique_name(&mut taken, &song.title, format.extension()), options)?;
        zip.write_all(render(song, format).as_bytes())?;
    }
    zip.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::from_text::plain_text;

    fn song() -> Song {
        plain_text("Title: Grace & Peace\nAuthor: John Newton\nKey: G\nCCLI: 22025\n\n[Verse 1]\nAmazing <grace>\nhow sweet\n\n[Chorus]\nSing\n\n[Verse 1]\n\n[Chorus]", "x").into_song().unwrap()
    }

    #[test]
    fn openlyrics_output_is_read_back_by_the_importer() {
        let song = song();
        let back = core_engine::openlyrics::parse(&openlyrics(&song)).unwrap();
        assert_eq!(back.title, "Grace & Peace");
        assert_eq!(back.credits.ccli.as_deref(), Some("22025"));
        let order = |s: &Song| s.current.arrangement.iter().filter_map(|id| s.current.section(id)).map(|x| x.lyrics.clone()).collect::<Vec<_>>();
        assert_eq!(order(&back), order(&song));
        assert_eq!(order(&back)[0], "Amazing <grace>\nhow sweet");
    }

    #[test]
    fn text_output_is_read_back_by_the_importer() {
        let song = song();
        let back = plain_text(&text(&song), "x").into_song().unwrap();
        assert_eq!((back.title.as_str(), back.key.as_deref()), ("Grace & Peace", Some("G")));
        assert_eq!(back.current.arrangement.len(), 4);
    }

    #[test]
    fn a_zip_holds_one_file_per_song_with_distinct_names() {
        let mut buffer = std::io::Cursor::new(Vec::new());
        write_zip(&[song(), song()], Format::Text, &mut buffer).unwrap();
        let archive = zip::ZipArchive::new(std::io::Cursor::new(buffer.into_inner())).unwrap();
        let mut names: Vec<String> = archive.file_names().map(|n| n.unwrap().into_owned()).collect();
        names.sort();
        assert_eq!(names, ["Grace _ Peace (2).txt", "Grace _ Peace.txt"]);
    }
}
