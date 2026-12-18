use std::collections::VecDeque;
use std::sync::Mutex;

use serde::Serialize;

pub const CAPACITY: usize = 750;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LogEntry {
    pub at_ms: i64,
    pub source: String,
    pub what: String,
    pub ok: bool,
    pub note: Option<String>,
}

#[derive(Default)]
pub struct ActionLog {
    entries: Mutex<VecDeque<LogEntry>>,
}

impl ActionLog {
    pub fn record(&self, at_ms: i64, source: &str, what: String, result: &Result<bool, String>) {
        let (ok, note) = match result {
            Ok(true) => (true, None),
            Ok(false) => (true, Some("Already that way".to_string())),
            Err(message) => (false, Some(message.clone())),
        };
        let mut entries = self.entries.lock().expect("action log poisoned");
        if entries.len() == CAPACITY {
            entries.pop_front();
        }
        entries.push_back(LogEntry { at_ms, source: source.into(), what, ok, note });
    }

    pub fn latest(&self, limit: usize) -> Vec<LogEntry> {
        let entries = self.entries.lock().expect("action log poisoned");
        entries.iter().rev().take(limit).cloned().collect::<Vec<_>>().into_iter().rev().collect()
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.entries.lock().expect("action log poisoned").len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_keeps_the_latest_events_in_order() {
        let log = ActionLog::default();
        for n in 0..CAPACITY + 10 {
            log.record(n as i64, "key", format!("next {n}"), &Ok(true));
        }
        assert_eq!(log.len(), CAPACITY);
        let last = log.latest(2);
        assert_eq!((last[0].at_ms, last[1].at_ms), (CAPACITY as i64 + 8, CAPACITY as i64 + 9));
        assert_eq!(log.latest(1000).first().map(|e| e.at_ms), Some(10));
    }

    #[test]
    fn a_refusal_says_why() {
        let log = ActionLog::default();
        log.record(1, "phone Anna", "black".into(), &Err("viewers cannot".into()));
        log.record(2, "key", "black".into(), &Ok(false));
        let entries = log.latest(10);
        assert!(!entries[0].ok && entries[0].note.as_deref() == Some("viewers cannot"));
        assert!(entries[1].ok && entries[1].note.is_some());
    }
}
