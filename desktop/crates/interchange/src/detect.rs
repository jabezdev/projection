use std::io::Read;
use std::path::Path;

use crate::draft::Draft;
use crate::text::{decode, extension, file_stem};
use crate::{chordpro, easyworship, from_text, openlp, opensong, propresenter, songbeamer, songselect, sqlite_util};

pub struct Parsed {
    pub source: String,
    pub result: Result<Draft, String>,
}

const MAX_FILE: u64 = 64 * 1024 * 1024;
const MAX_ENTRIES: usize = 5000;
const MAX_TOTAL: u64 = 1024 * 1024 * 1024;

pub const EXTENSIONS: [&str; 20] = ["xml", "cho", "chordpro", "chopro", "crd", "onsong", "txt", "text", "lyrics", "usr", "sng", "pro", "pro6", "probundle", "sqlite", "sqlite3", "db", "zip", "md", "opensong"];

fn one(source: &str, result: anyhow::Result<Draft>) -> Vec<Parsed> {
    vec![Parsed { source: source.to_string(), result: result.map_err(|e| format!("{e:#}")) }]
}

fn xml_song(source: &str, text: &str) -> Vec<Parsed> {
    let title = file_stem(source);
    let lower = text.to_lowercase();
    if lower.contains("openlyrics") || lower.contains("<properties") {
        return one(source, core_engine::openlyrics::parse(text).map(|song| Draft { title: song.title, credits: song.credits, key: song.key, sections: song.current.sections, arrangement: song.current.arrangement, notes: Vec::new() }));
    }
    if lower.contains("<rvpresentationdocument") {
        return one(source, propresenter::parse_pro6(text, &title));
    }
    one(source, opensong::parse(text, &title))
}

fn text_song(source: &str, text: &str) -> Vec<Parsed> {
    let title = file_stem(source);
    if songselect::is_usr(text) {
        return one(source, Ok(songselect::parse_usr(text, &title)));
    }
    if songbeamer::is_sng(text) {
        return one(source, Ok(songbeamer::parse(text, &title)));
    }
    one(source, Ok(from_text::plain_text(text, &title)))
}

fn zip_entries(source: &str, bytes: &[u8]) -> Vec<Parsed> {
    let mut archive = match zip::ZipArchive::new(std::io::Cursor::new(bytes)) {
        Ok(archive) => archive,
        Err(e) => return one(source, Err(anyhow::anyhow!("cannot open the zip file: {e}"))),
    };
    let mut out = Vec::new();
    let mut total = 0u64;
    for index in 0..archive.len().min(MAX_ENTRIES) {
        let Ok(entry) = archive.by_index(index) else { continue };
        let name = entry.name().map(|n| n.into_owned()).unwrap_or_default();
        let ext = extension(&name);
        if entry.is_dir() || name.starts_with("__MACOSX") || !(EXTENSIONS.contains(&ext.as_str()) || ext.is_empty()) || ["zip", "db", "sqlite", "sqlite3"].contains(&ext.as_str()) {
            continue;
        }
        let mut data = Vec::new();
        if entry.size() > MAX_FILE || entry.take(MAX_FILE).read_to_end(&mut data).is_err() {
            out.push(Parsed { source: name, result: Err("the file is too large or damaged".into()) });
            continue;
        }
        total += data.len() as u64;
        if total > MAX_TOTAL {
            out.push(Parsed { source: name, result: Err("the zip file holds more than 1 GB of songs; split it".into()) });
            break;
        }
        out.extend(read_named(&name, &data));
    }
    if out.is_empty() {
        out = one(source, Err(anyhow::anyhow!("the zip file has no songs PALTO can read")));
    }
    out
}

pub fn read_named(name: &str, bytes: &[u8]) -> Vec<Parsed> {
    let ext = extension(name);
    let title = file_stem(name);
    match ext.as_str() {
        "pro6" => one(name, propresenter::parse_pro6(&decode(bytes), &title)),
        "probundle" | "zip" => zip_entries(name, bytes),
        "pro" if std::str::from_utf8(bytes).is_ok_and(|t| t.trim_start().starts_with('{') || t.contains("{title")) => one(name, Ok(chordpro::parse(&decode(bytes), &title))),
        "pro" => one(name, propresenter::parse_pro7(bytes, &title)),
        "xml" | "opensong" => xml_song(name, &decode(bytes)),
        "cho" | "chordpro" | "chopro" | "crd" | "onsong" => one(name, Ok(chordpro::parse(&decode(bytes), &title))),
        "txt" | "text" | "lyrics" | "md" | "usr" | "sng" => text_song(name, &decode(bytes)),
        "" => {
            let text = decode(bytes);
            if text.trim_start().starts_with("<?xml") || text.trim_start().starts_with("<song") { xml_song(name, &text) } else { text_song(name, &text) }
        }
        other => one(name, Err(anyhow::anyhow!("PALTO cannot read .{other} files yet"))),
    }
}

fn database(path: &Path) -> Vec<Parsed> {
    let source = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let name = source.to_lowercase();
    let outcome = if name == "songs.db" || name == "songwords.db" || easyworship::is_easyworship(path) {
        easyworship::read(path)
    } else {
        sqlite_util::open(path).and_then(|c| if openlp::is_openlp(&c) { openlp::read(path) } else { Err(anyhow::anyhow!("this database is not an OpenLP or EasyWorship song library")) })
    };
    match outcome {
        Ok(drafts) => drafts.into_iter().enumerate().map(|(i, d)| Parsed { source: format!("{source} #{}", i + 1), result: d.map_err(|e| format!("{e:#}")) }).collect(),
        Err(e) => one(&source, Err(e)),
    }
}

pub fn read_path(path: &Path) -> Vec<Parsed> {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if ["db", "sqlite", "sqlite3"].contains(&extension(&name).as_str()) {
        return database(path);
    }
    match std::fs::metadata(path) {
        Ok(meta) if meta.len() > MAX_FILE => one(&name, Err(anyhow::anyhow!("the file is larger than 64 MB"))),
        Ok(_) => match std::fs::read(path) {
            Ok(bytes) => read_named(&name, &bytes),
            Err(e) => one(&name, Err(anyhow::anyhow!("cannot read the file: {e}"))),
        },
        Err(e) => one(&name, Err(anyhow::anyhow!("cannot open the file: {e}"))),
    }
}

pub fn fingerprint(title: &str, lyrics: &[&str]) -> String {
    let words = |text: &str| text.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    format!("{}|{}", words(title), lyrics.iter().map(|l| words(l)).collect::<Vec<_>>().join("|"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(parsed: &[Parsed]) -> &Draft {
        parsed[0].result.as_ref().unwrap()
    }

    #[test]
    fn files_are_read_by_extension_and_content() {
        assert_eq!(ok(&read_named("Grace.cho", b"{title: Grace}\n{sov}\nOne\n{eov}")).title, "Grace");
        assert_eq!(ok(&read_named("a.txt", b"Title: Hi\n\nVerse 1\nOne")).title, "Hi");
        assert_eq!(ok(&read_named("My Song", b"Verse 1\nOne\ntwo")).title, "My Song");
        assert_eq!(ok(&read_named("x.xml", b"<song><title>Open</title><lyrics>[V1]\n One</lyrics></song>")).title, "Open");
        assert!(read_named("x.docx", b"x")[0].result.is_err());
    }

    #[test]
    fn a_zip_of_songs_gives_one_result_per_file() {
        let mut buffer = std::io::Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut buffer);
            for name in ["a.txt", "b.cho", "notes.png"] {
                zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
                std::io::Write::write_all(&mut zip, b"Verse 1\nOne").unwrap();
            }
            zip.finish().unwrap();
        }
        let parsed = read_named("songs.zip", &buffer.into_inner());
        assert_eq!(parsed.iter().map(|p| p.source.as_str()).collect::<Vec<_>>(), ["a.txt", "b.cho"]);
    }

    #[test]
    fn duplicates_ignore_case_and_punctuation() {
        assert_eq!(fingerprint("Amazing Grace!", &["How sweet,", "the sound"]), fingerprint("amazing grace", &["how sweet", "THE SOUND"]));
        assert_ne!(fingerprint("A", &["one"]), fingerprint("A", &["two"]));
    }
}
