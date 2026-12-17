use std::path::Path;

use serde_json::Value;

fn fold(c: char) -> char {
    if c == '\\' {
        '/'
    } else if cfg!(windows) {
        c.to_ascii_lowercase()
    } else {
        c
    }
}

pub fn replace_prefix(text: &str, old: &str, new: &str) -> Option<String> {
    let old = old.trim_end_matches(['/', '\\']);
    if old.is_empty() || new.is_empty() {
        return None;
    }
    let mut chars = text.char_indices();
    for expected in old.chars() {
        let (_, c) = chars.next()?;
        if fold(c) != fold(expected) {
            return None;
        }
    }
    let rest = &text[chars.next().map_or(text.len(), |(i, _)| i)..];
    if !(rest.is_empty() || rest.starts_with(['/', '\\'])) && !text[..text.len() - rest.len()].ends_with(['/', '\\']) {
        return None;
    }
    let separator = if new.contains('\\') && !new.contains('/') { '\\' } else { '/' };
    let rest: String = rest.chars().map(|c| if c == '/' || c == '\\' { separator } else { c }).collect();
    Some(format!("{}{rest}", new.trim_end_matches(['/', '\\'])))
}

pub fn rewrite_value(value: &mut Value, old: &str, new: &str) -> usize {
    match value {
        Value::String(text) => match replace_prefix(text, old, new) {
            Some(changed) => {
                *text = changed;
                1
            }
            None => 0,
        },
        Value::Array(items) => items.iter_mut().map(|v| rewrite_value(v, old, new)).sum(),
        Value::Object(map) => map.values_mut().map(|v| rewrite_value(v, old, new)).sum(),
        _ => 0,
    }
}

pub fn rewrite_json_file(path: &Path, old: &str, new: &str) -> anyhow::Result<usize> {
    let Ok(bytes) = std::fs::read(path) else { return Ok(0) };
    let mut value: Value = serde_json::from_slice(&bytes)?;
    let changed = rewrite_value(&mut value, old, new);
    if changed > 0 {
        std::fs::write(path, serde_json::to_vec_pretty(&value)?)?;
    }
    Ok(changed)
}

pub fn rewrite_database(path: &Path, old: &str, new: &str) -> anyhow::Result<usize> {
    let connection = rusqlite::Connection::open(path)?;
    let mut changed = 0;
    let exists = |table: &str| connection.query_row("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1", [table], |_| Ok(())).is_ok();
    if exists("media_path") {
        let rows: Vec<(String, String)> = connection.prepare("SELECT media_id, path FROM media_path")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        for (id, current) in rows {
            if let Some(path) = replace_prefix(&current, old, new) {
                connection.execute("UPDATE media_path SET path = ?2 WHERE media_id = ?1", rusqlite::params![id, path])?;
                changed += 1;
            }
        }
    }
    if exists("device_binding") {
        let rows: Vec<(String, String)> = connection.prepare("SELECT item_id, body FROM device_binding")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        for (id, body) in rows {
            let Ok(mut value) = serde_json::from_str::<Value>(&body) else { continue };
            let count = rewrite_value(&mut value, old, new);
            if count > 0 {
                connection.execute("UPDATE device_binding SET body = ?2 WHERE item_id = ?1", rusqlite::params![id, serde_json::to_string(&value)?])?;
                changed += count;
            }
        }
    }
    Ok(changed)
}

pub fn rewrite_folder(dir: &Path, old: &str, new: &str) -> anyhow::Result<usize> {
    let mut changed = 0;
    let database = dir.join("app.db");
    if database.exists() {
        changed += rewrite_database(&database, old, new)?;
    }
    for name in crate::restore::SETTINGS_FILES {
        changed += rewrite_json_file(&dir.join(name), old, new).unwrap_or(0);
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_whole_folder_prefixes_are_replaced() {
        assert_eq!(replace_prefix("/old/data/media/a.png", "/old/data", "/new").as_deref(), Some("/new/media/a.png"));
        assert_eq!(replace_prefix("/old/data", "/old/data/", "/new").as_deref(), Some("/new"));
        assert_eq!(replace_prefix("/old/database/a.png", "/old/data", "/new"), None);
        assert_eq!(replace_prefix("/elsewhere/a.png", "/old/data", "/new"), None);
        assert_eq!(replace_prefix("C:\\Users\\x\\PALTO\\media\\a.png", "C:\\Users\\x\\PALTO", "D:\\Church").as_deref(), Some("D:\\Church\\media\\a.png"));
        assert_eq!(replace_prefix("C:\\Users\\x\\PALTO\\media\\a.png", "C:/Users/x/PALTO", "D:/Church").as_deref(), Some("D:/Church/media/a.png"));
    }

    #[test]
    fn json_strings_anywhere_are_rewritten() {
        let mut value: Value = serde_json::json!({ "logoPath": "/old/logo.png", "list": ["/old/a", "/other/b"], "n": 3 });
        assert_eq!(rewrite_value(&mut value, "/old", "/new"), 2);
        assert_eq!(value["logoPath"], "/new/logo.png");
    }

    #[test]
    fn database_paths_and_slide_bindings_follow_the_move() {
        let db = crate::sqlite_util::temp_db("CREATE TABLE media_path (media_id TEXT PRIMARY KEY, path TEXT NOT NULL); CREATE TABLE device_binding (item_id TEXT PRIMARY KEY, body TEXT NOT NULL); INSERT INTO media_path VALUES ('m', '/old/media/a.png'), ('x', '/usb/b.png'); INSERT INTO device_binding VALUES ('i', '{\"slides\":[\"/old/media/s1.png\"]}');");
        assert_eq!(rewrite_database(&db, "/old", "/new").unwrap(), 2);
        let connection = rusqlite::Connection::open(&db).unwrap();
        let path: String = connection.query_row("SELECT path FROM media_path WHERE media_id = 'm'", [], |r| r.get(0)).unwrap();
        let body: String = connection.query_row("SELECT body FROM device_binding", [], |r| r.get(0)).unwrap();
        assert_eq!(path, "/new/media/a.png");
        assert!(body.contains("/new/media/s1.png"));
        std::fs::remove_file(db).unwrap();
    }
}
