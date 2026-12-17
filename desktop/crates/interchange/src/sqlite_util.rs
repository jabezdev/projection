use std::path::Path;

use rusqlite::{Connection, OpenFlags};

pub fn open(path: &Path) -> anyhow::Result<Connection> {
    let mut header = [0u8; 16];
    std::io::Read::read_exact(&mut std::fs::File::open(path)?, &mut header).map_err(|_| anyhow::anyhow!("the file is too small to be a database"))?;
    anyhow::ensure!(&header == b"SQLite format 3\0", "this is not a SQLite database (older EasyWorship 2009 libraries use another format: open them in EasyWorship 6 or 7 first)");
    Ok(Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)?)
}

pub fn has_table(connection: &Connection, name: &str) -> bool {
    connection.query_row("SELECT 1 FROM sqlite_master WHERE type = 'table' AND lower(name) = lower(?1)", [name], |_| Ok(())).is_ok()
}

pub fn columns(connection: &Connection, table: &str) -> Vec<String> {
    connection
        .prepare(&format!("SELECT * FROM \"{table}\" LIMIT 0"))
        .map(|s| s.column_names().iter().map(|c| c.to_lowercase()).collect())
        .unwrap_or_default()
}

pub fn text_of(value: rusqlite::types::ValueRef<'_>) -> String {
    match value {
        rusqlite::types::ValueRef::Text(bytes) | rusqlite::types::ValueRef::Blob(bytes) => crate::text::decode(bytes),
        rusqlite::types::ValueRef::Integer(n) => n.to_string(),
        rusqlite::types::ValueRef::Real(n) => n.to_string(),
        rusqlite::types::ValueRef::Null => String::new(),
    }
}

#[cfg(test)]
pub fn temp_db(setup: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("interchange-test-{}.db", protocol::model::new_id()));
    Connection::open(&path).unwrap().execute_batch(setup).unwrap();
    path
}
