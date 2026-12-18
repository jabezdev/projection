use anyhow::{Context, Result};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use super::Repository;

const MAX_RECENTS: usize = 50;
const FAV_TRANSLATIONS_KEY: &str = "bible_favourite_translations";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BibleBookmark {
    pub id: String,
    pub reference: String,
    pub translation: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parallel: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub at_ms: i64,
}

fn clean_opt(value: Option<&str>) -> Option<String> {
    value.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

fn bookmark_key(reference: &str, translation: &str, parallel: Option<&str>) -> String {
    format!(
        "{}|{}|{}",
        reference.trim().to_lowercase(),
        translation.trim().to_lowercase(),
        parallel.unwrap_or("").trim().to_lowercase()
    )
}

impl Repository {
    pub fn list_bible_recents(&self, limit: usize) -> Result<Vec<BibleBookmark>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, reference, translation, parallel, look, used_at_ms FROM bible_recent ORDER BY used_at_ms DESC LIMIT ?1")
            .context("prepare list_bible_recents")?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(BibleBookmark {
                id: row.get(0)?,
                reference: row.get(1)?,
                translation: row.get(2)?,
                parallel: row.get(3)?,
                look: row.get(4)?,
                label: None,
                at_ms: row.get(5)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().context("read bible recents")
    }

    pub fn record_bible_recent(
        &self,
        reference: &str,
        translation: &str,
        parallel: Option<&str>,
        look: Option<&str>,
        now_ms: i64,
    ) -> Result<BibleBookmark> {
        let reference = reference.trim();
        let translation = translation.trim();
        anyhow::ensure!(!reference.is_empty(), "reference is empty");
        let parallel = clean_opt(parallel);
        let look = clean_opt(look);
        let id = bookmark_key(reference, translation, parallel.as_deref());
        self.atomic(|| {
            self.conn.execute(
                "INSERT INTO bible_recent (id, reference, translation, parallel, look, used_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(id) DO UPDATE SET reference = excluded.reference, look = excluded.look, used_at_ms = excluded.used_at_ms",
                params![id, reference, translation, parallel, look, now_ms],
            )?;
            self.conn.execute(
                "DELETE FROM bible_recent WHERE id NOT IN (SELECT id FROM bible_recent ORDER BY used_at_ms DESC LIMIT ?1)",
                params![MAX_RECENTS as i64],
            )?;
            Ok(())
        })?;
        Ok(BibleBookmark {
            id,
            reference: reference.to_string(),
            translation: translation.to_string(),
            parallel,
            look,
            label: None,
            at_ms: now_ms,
        })
    }

    pub fn clear_bible_recents(&self) -> Result<()> {
        self.conn.execute("DELETE FROM bible_recent", []).context("clear bible recents")?;
        Ok(())
    }

    pub fn list_bible_favourites(&self) -> Result<Vec<BibleBookmark>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, reference, translation, parallel, look, label, created_at_ms FROM bible_favourite ORDER BY created_at_ms DESC")
            .context("prepare list_bible_favourites")?;
        let rows = stmt.query_map([], |row| {
            Ok(BibleBookmark {
                id: row.get(0)?,
                reference: row.get(1)?,
                translation: row.get(2)?,
                parallel: row.get(3)?,
                look: row.get(4)?,
                label: row.get(5)?,
                at_ms: row.get(6)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().context("read bible favourites")
    }

    pub fn save_bible_favourite(
        &self,
        reference: &str,
        translation: &str,
        parallel: Option<&str>,
        look: Option<&str>,
        label: Option<&str>,
        now_ms: i64,
    ) -> Result<BibleBookmark> {
        let reference = reference.trim();
        let translation = translation.trim();
        anyhow::ensure!(!reference.is_empty(), "reference is empty");
        let parallel = clean_opt(parallel);
        let look = clean_opt(look);
        let label = clean_opt(label);
        let id = bookmark_key(reference, translation, parallel.as_deref());
        self.conn
            .execute(
                "INSERT INTO bible_favourite (id, reference, translation, parallel, look, label, created_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(id) DO UPDATE SET reference = excluded.reference, look = excluded.look, label = excluded.label",
                params![id, reference, translation, parallel, look, label, now_ms],
            )
            .context("save bible favourite")?;
        Ok(BibleBookmark {
            id,
            reference: reference.to_string(),
            translation: translation.to_string(),
            parallel,
            look,
            label,
            at_ms: now_ms,
        })
    }

    pub fn delete_bible_favourite(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM bible_favourite WHERE id = ?1", params![id]).context("delete bible favourite")?;
        Ok(())
    }

    pub fn list_favourite_bibles(&self) -> Result<Vec<String>> {
        let raw: Option<String> = self
            .conn
            .query_row("SELECT value FROM app_meta WHERE key = ?1", params![FAV_TRANSLATIONS_KEY], |row| row.get(0))
            .optional()
            .context("read favourite bibles")?;
        Ok(raw.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default())
    }

    pub fn toggle_favourite_bible(&self, id: &str) -> Result<Vec<String>> {
        let mut list = self.list_favourite_bibles()?;
        if let Some(pos) = list.iter().position(|x| x == id) {
            list.remove(pos);
        } else {
            list.push(id.to_string());
        }
        let encoded = serde_json::to_string(&list)?;
        self.conn
            .execute(
                "INSERT INTO app_meta (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![FAV_TRANSLATIONS_KEY, encoded],
            )
            .context("save favourite bibles")?;
        Ok(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_repo() -> Repository {
        static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let id = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("palto-bible-history-{}-{id}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        Repository::new(path).unwrap()
    }

    #[test]
    fn recents_deduplicate_cap_and_clear() {
        let repo = temp_repo();
        repo.record_bible_recent("John 3:16", "kjv", None, None, 100).unwrap();
        repo.record_bible_recent("Psalms 23:1-6", "kjv", Some("adb1905"), None, 200).unwrap();
        repo.record_bible_recent("John 3:16", "kjv", None, Some("bible-reading"), 300).unwrap();
        let list = repo.list_bible_recents(20).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].reference, "John 3:16");
        assert_eq!(list[0].look.as_deref(), Some("bible-reading"));
        assert_eq!(list[1].reference, "Psalms 23:1-6");

        for i in 0..60 {
            repo.record_bible_recent(&format!("Psalms 119:{}", i + 1), "kjv", None, None, 400 + i).unwrap();
        }
        assert_eq!(repo.list_bible_recents(100).unwrap().len(), MAX_RECENTS);

        repo.clear_bible_recents().unwrap();
        assert!(repo.list_bible_recents(20).unwrap().is_empty());
    }

    #[test]
    fn favourites_and_favourite_translations_persist() {
        let repo = temp_repo();
        let fav = repo.save_bible_favourite("Numbers 6:24-26", "kjv", None, None, Some("Benediction"), 100).unwrap();
        let listed = repo.list_bible_favourites().unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].label.as_deref(), Some("Benediction"));

        repo.delete_bible_favourite(&fav.id).unwrap();
        assert!(repo.list_bible_favourites().unwrap().is_empty());

        assert_eq!(repo.toggle_favourite_bible("adb1905").unwrap(), vec!["adb1905"]);
        assert_eq!(repo.toggle_favourite_bible("kjv").unwrap(), vec!["adb1905", "kjv"]);
        assert_eq!(repo.toggle_favourite_bible("adb1905").unwrap(), vec!["kjv"]);
    }
}
