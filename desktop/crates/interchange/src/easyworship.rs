use std::collections::HashMap;
use std::path::Path;

use protocol::model::Author;

use crate::draft::{non_empty, year_in, Draft};
use crate::from_text::draft_from_cleaned;
use crate::paste::clean;
use crate::rtf;
use crate::sqlite_util::{columns, has_table, open, text_of};

pub fn words_path(songs: &Path) -> std::path::PathBuf {
    let name = songs.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
    let sibling = if name == "songwords.db" { "Songs.db" } else { "SongWords.db" };
    let direct = songs.with_file_name(sibling);
    if direct.exists() {
        return direct;
    }
    std::fs::read_dir(songs.parent().unwrap_or(Path::new("."))).into_iter().flatten().flatten().map(|e| e.path()).find(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.eq_ignore_ascii_case(sibling))).unwrap_or(direct)
}

pub fn is_easyworship(songs: &Path) -> bool {
    open(songs).is_ok_and(|c| has_table(&c, "song")) && words_path(songs).exists()
}

fn readable(words: &str) -> String {
    if words.trim_start().starts_with("{\\rtf") { rtf::to_text(words) } else { words.to_string() }
}

pub fn read(selected: &Path) -> anyhow::Result<Vec<anyhow::Result<Draft>>> {
    let name = selected.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
    let (songs_path, words_file) = if name == "songwords.db" { (words_path(selected), selected.to_path_buf()) } else { (selected.to_path_buf(), words_path(selected)) };
    anyhow::ensure!(words_file.exists(), "SongWords.db was not found next to {}. Pick the Songs.db inside EasyWorship's Databases folder.", songs_path.display());
    let songs = open(&songs_path)?;
    anyhow::ensure!(has_table(&songs, "song"), "this is not an EasyWorship 6 or 7 song library");
    let words = open(&words_file)?;
    anyhow::ensure!(has_table(&words, "word"), "SongWords.db has no song words");
    let mut by_song: HashMap<i64, String> = HashMap::new();
    {
        let mut statement = words.prepare("SELECT song_id, words FROM word ORDER BY song_id, rowid")?;
        let rows = statement.query_map([], |row| Ok((row.get::<_, i64>(0)?, text_of(row.get_ref(1)?))))?;
        for row in rows {
            let (id, text) = row?;
            let text = readable(&text);
            by_song.entry(id).and_modify(|existing| { existing.push_str("\n\n"); existing.push_str(&text); }).or_insert(text);
        }
    }
    let wanted = columns(&songs, "song");
    let pick = |names: &[&str]| names.iter().find(|n| wanted.iter().any(|c| c == **n)).map(|n| n.to_string());
    let title_col = pick(&["title"]).ok_or_else(|| anyhow::anyhow!("the song table has no title column"))?;
    let select: Vec<String> = ["author", "copyright", "administrator", "reference_number", "vendor_id", "description"].iter().filter(|c| wanted.iter().any(|w| w == *c)).map(|c| c.to_string()).collect();
    let sql = format!("SELECT rowid, {title_col}{} FROM song ORDER BY rowid", select.iter().map(|c| format!(", {c}")).collect::<String>());
    let mut statement = songs.prepare(&sql)?;
    let rows = statement.query_map([], |row| {
        let id: i64 = row.get(0)?;
        let mut fields = HashMap::new();
        let title = text_of(row.get_ref(1)?);
        for (i, column) in select.iter().enumerate() {
            fields.insert(column.clone(), text_of(row.get_ref(i + 2)?));
        }
        Ok((id, title, fields))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (id, title, fields) = row?;
        let text = by_song.get(&id).cloned().unwrap_or_default();
        let mut cleaned = clean(&text);
        let field = |name: &str| fields.get(name).and_then(|v| non_empty(v));
        cleaned.credits.authors = field("author").map(|a| a.split([',', '|', '/']).filter_map(non_empty).map(|name| Author { name, role: None }).collect()).unwrap_or_default();
        cleaned.credits.copyright = field("copyright");
        cleaned.credits.year = cleaned.credits.copyright.as_deref().and_then(year_in);
        cleaned.credits.ccli = field("reference_number").or_else(|| field("vendor_id")).filter(|v| v.chars().all(|c| c.is_ascii_digit()) && v != "0");
        cleaned.title = None;
        let mut draft = draft_from_cleaned(cleaned, &title);
        draft.title = non_empty(&title).unwrap_or_else(|| "Untitled".into());
        out.push(Ok(draft));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sqlite_util::temp_db;

    #[test]
    fn songs_and_words_are_joined_across_the_two_databases() {
        let songs = temp_db("CREATE TABLE song (title TEXT, author TEXT, copyright TEXT, reference_number TEXT); INSERT INTO song VALUES ('Grace', 'John Newton', '1779 PD', '22025');");
        let dir = std::env::temp_dir().join(format!("ew-{}", protocol::model::new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let songs_final = dir.join("Songs.db");
        std::fs::rename(&songs, &songs_final).unwrap();
        let words_src = temp_db(r"CREATE TABLE word (song_id INTEGER, words TEXT); INSERT INTO word VALUES (1, '{\rtf1\ansi Verse 1\par Amazing grace\par How sweet\par\par Chorus\par My chains}');");
        std::fs::rename(&words_src, dir.join("SongWords.db")).unwrap();
        assert!(is_easyworship(&songs_final));
        let draft = read(&songs_final).unwrap().into_iter().next().unwrap().unwrap();
        assert_eq!((draft.title.as_str(), draft.credits.ccli.as_deref(), draft.credits.year), ("Grace", Some("22025"), Some(1779)));
        assert_eq!(draft.sections.iter().map(|s| s.code()).collect::<Vec<_>>(), ["V1", "C"]);
        assert_eq!(draft.sections[0].lyrics, "Amazing grace\nHow sweet");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_missing_words_database_is_explained() {
        let songs = temp_db("CREATE TABLE song (title TEXT)");
        assert!(read(&songs).unwrap_err().to_string().contains("SongWords.db"));
        std::fs::remove_file(songs).unwrap();
    }
}
