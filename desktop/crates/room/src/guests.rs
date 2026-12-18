use serde::{Deserialize, Serialize};

pub const MAX_GUESTS: usize = 20;
const HOUR_MS: i64 = 3_600_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guest {
    pub id: String,
    pub token: String,
    pub label: String,
    pub expires_ms: i64,
    pub max_files: u32,
    #[serde(default)]
    pub used: u32,
}

impl Guest {
    pub fn new(id: String, token: String, label: &str, hours: u32, max_files: u32, now_ms: i64) -> Self {
        let label: String = label.trim().chars().take(60).collect();
        Self { id, token, label: if label.is_empty() { "Guest".into() } else { label }, expires_ms: now_ms + i64::from(hours.clamp(1, 24 * 30)) * HOUR_MS, max_files: max_files.clamp(1, 50), used: 0 }
    }

    pub fn open(&self, now_ms: i64) -> bool {
        self.expires_ms > now_ms && self.used < self.max_files
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guest_link_expires_and_runs_out() {
        let mut guest = Guest::new("a".into(), "t".into(), "  Pastor Lee ", 2, 3, 1_000);
        assert_eq!(guest.label, "Pastor Lee");
        assert!(guest.open(1_000));
        assert!(!guest.open(1_000 + 2 * HOUR_MS));
        guest.used = 3;
        assert!(!guest.open(1_000));
    }

    #[test]
    fn limits_are_clamped_and_a_blank_label_gets_a_name() {
        let guest = Guest::new("a".into(), "t".into(), "", 0, 0, 0);
        assert_eq!((guest.label.as_str(), guest.max_files, guest.expires_ms), ("Guest", 1, HOUR_MS));
    }
}
