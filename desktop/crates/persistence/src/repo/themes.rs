use anyhow::{Context, Result};
use protocol::model::Theme;
use rusqlite::params;

use super::Repository;

const TABLE: &str = "CREATE TABLE IF NOT EXISTS theme (id TEXT PRIMARY KEY, name TEXT NOT NULL, body TEXT NOT NULL, updated_at_ms INTEGER NOT NULL DEFAULT 0)";

impl Repository {
    fn theme_table(&self) -> Result<()> {
        self.conn.execute(TABLE, []).context("create theme table")?;
        Ok(())
    }

    pub fn list_themes(&self) -> Result<Vec<Theme>> {
        self.theme_table()?;
        let mut statement = self.conn.prepare("SELECT body FROM theme ORDER BY name COLLATE NOCASE, id")?;
        let bodies = statement.query_map([], |row| row.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        bodies.iter().map(|b| serde_json::from_str(b).context("decode theme")).collect()
    }

    pub fn save_theme(&self, theme: &Theme, now_ms: i64) -> Result<()> {
        self.theme_table()?;
        self.conn
            .execute(
                "INSERT INTO theme(id, name, body, updated_at_ms) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(id) DO UPDATE SET name = ?2, body = ?3, updated_at_ms = ?4",
                params![theme.id, theme.name, serde_json::to_string(theme)?, now_ms],
            )
            .context("save theme")?;
        Ok(())
    }

    pub fn delete_theme(&self, id: &str) -> Result<bool> {
        self.theme_table()?;
        Ok(self.conn.execute("DELETE FROM theme WHERE id = ?1", params![id])? > 0)
    }

    pub fn seed_themes(&self, presets: Vec<Theme>, now_ms: i64) -> Result<()> {
        self.theme_table()?;
        let count: i64 = self.conn.query_row("SELECT COUNT(*) FROM theme", [], |row| row.get(0))?;
        if count > 0 {
            return Ok(());
        }
        presets.iter().try_for_each(|theme| self.save_theme(theme, now_ms))
    }
}
