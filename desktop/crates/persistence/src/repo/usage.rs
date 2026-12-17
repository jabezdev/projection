use anyhow::{Context, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};

use super::Repository;

const TABLE: &str = "CREATE TABLE IF NOT EXISTS song_usage (
    service_id TEXT NOT NULL, song_id TEXT NOT NULL, title TEXT NOT NULL, ccli TEXT,
    service_title TEXT NOT NULL, at_ms INTEGER NOT NULL, PRIMARY KEY (service_id, song_id)
); CREATE INDEX IF NOT EXISTS song_usage_by_time ON song_usage(at_ms)";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageRecord {
    pub service_id: String,
    pub service_title: String,
    pub song_id: String,
    pub title: String,
    pub ccli: Option<String>,
    pub at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageSong {
    pub song_id: String,
    pub title: String,
    pub ccli: Option<String>,
    pub count: u32,
    pub last_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UsageReport {
    pub services: u32,
    pub songs: Vec<UsageSong>,
}

impl Repository {
    fn usage_table(&self) -> Result<()> {
        self.conn.execute_batch(TABLE).context("create song usage table")
    }

    pub fn record_usage(&self, record: &UsageRecord) -> Result<bool> {
        self.usage_table()?;
        let added = self
            .conn
            .execute(
                "INSERT OR IGNORE INTO song_usage(service_id, song_id, title, ccli, service_title, at_ms) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![record.service_id, record.song_id, record.title, record.ccli, record.service_title, record.at_ms],
            )
            .context("record song usage")?;
        Ok(added > 0)
    }

    pub fn usage_report(&self, from_ms: i64, to_ms: i64) -> Result<UsageReport> {
        self.usage_table()?;
        let services = self.conn.query_row("SELECT COUNT(DISTINCT service_id) FROM song_usage WHERE at_ms >= ?1 AND at_ms < ?2", params![from_ms, to_ms], |row| row.get(0))?;
        let mut statement = self.conn.prepare(
            "SELECT song_id, title, ccli, COUNT(*), MAX(at_ms) FROM song_usage WHERE at_ms >= ?1 AND at_ms < ?2
             GROUP BY song_id ORDER BY COUNT(*) DESC, title COLLATE NOCASE, song_id",
        )?;
        let songs = statement
            .query_map(params![from_ms, to_ms], |row| Ok(UsageSong { song_id: row.get(0)?, title: row.get(1)?, ccli: row.get(2)?, count: row.get(3)?, last_ms: row.get(4)? }))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(UsageReport { services, songs })
    }

    pub fn clear_usage(&self, from_ms: i64, to_ms: i64) -> Result<usize> {
        self.usage_table()?;
        Ok(self.conn.execute("DELETE FROM song_usage WHERE at_ms >= ?1 AND at_ms < ?2", params![from_ms, to_ms])?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo() -> Repository {
        Repository::new(":memory:").unwrap()
    }

    fn record(service: &str, song: &str, title: &str, ccli: Option<&str>, at_ms: i64) -> UsageRecord {
        UsageRecord { service_id: service.into(), service_title: format!("Service {service}"), song_id: song.into(), title: title.into(), ccli: ccli.map(String::from), at_ms }
    }

    #[test]
    fn a_song_counts_once_per_service() {
        let repo = repo();
        assert!(repo.record_usage(&record("a", "grace", "Amazing Grace", Some("22025"), 10)).unwrap());
        assert!(!repo.record_usage(&record("a", "grace", "Amazing Grace", Some("22025"), 20)).unwrap());
        assert!(repo.record_usage(&record("b", "grace", "Amazing Grace", Some("22025"), 30)).unwrap());
        let report = repo.usage_report(0, 100).unwrap();
        assert_eq!(report.services, 2);
        assert_eq!(report.songs, [UsageSong { song_id: "grace".into(), title: "Amazing Grace".into(), ccli: Some("22025".into()), count: 2, last_ms: 30 }]);
    }

    #[test]
    fn the_report_covers_a_period_and_lists_the_most_sung_first() {
        let repo = repo();
        repo.record_usage(&record("a", "one", "One", None, 10)).unwrap();
        repo.record_usage(&record("a", "two", "Two", Some("2"), 10)).unwrap();
        repo.record_usage(&record("b", "two", "Two", Some("2"), 50)).unwrap();
        repo.record_usage(&record("c", "late", "Late", Some("3"), 500)).unwrap();
        let titles = |from, to| repo.usage_report(from, to).unwrap().songs.into_iter().map(|s| s.title).collect::<Vec<_>>();
        assert_eq!(titles(0, 100), ["Two", "One"]);
        assert_eq!(titles(40, 100), ["Two"]);
        assert_eq!(titles(0, 1000), ["Two", "Late", "One"]);
    }

    #[test]
    fn clearing_a_period_leaves_the_rest() {
        let repo = repo();
        repo.record_usage(&record("a", "one", "One", None, 10)).unwrap();
        repo.record_usage(&record("b", "one", "One", None, 500)).unwrap();
        assert_eq!(repo.clear_usage(0, 100).unwrap(), 1);
        assert_eq!(repo.usage_report(0, 1000).unwrap().songs[0].count, 1);
    }
}
