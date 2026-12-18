pub mod audience;
pub mod chat;
pub mod follow;
pub mod guests;
pub mod inbox;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use serde::{Deserialize, Serialize};
use tokio::sync::watch;

pub use audience::Audience;
pub use chat::Chat;
pub use guests::Guest;
pub use inbox::Inbox;

pub const FILENAME: &str = "room.json";
pub const INBOX_FOLDER: &str = "room-inbox";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Following {
    pub address: String,
    pub token: String,
    pub name: String,
    #[serde(default)]
    pub enabled: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Saved {
    #[serde(default)]
    pub congregation: bool,
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub guests: Vec<Guest>,
    #[serde(default)]
    pub following: Option<Following>,
}

pub struct State {
    pub saved: Saved,
    pub chat: Chat,
    pub inbox: Inbox,
    pub audience: Audience,
}

pub struct Room {
    state: Mutex<State>,
    version: watch::Sender<u64>,
    file: PathBuf,
}

pub fn random_id<const N: usize>() -> String {
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).expect("the system random source is available");
    hex::encode(bytes)
}

impl Room {
    pub fn load(dir: &Path) -> Self {
        let file = dir.join(FILENAME);
        let mut saved: Saved = std::fs::read(&file).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
        if saved.key.is_empty() {
            saved.key = random_id::<6>();
        }
        let state = State { saved, chat: Chat::default(), inbox: Inbox::new(dir.join(INBOX_FOLDER)), audience: Audience::default() };
        Self { state: Mutex::new(state), version: watch::channel(0).0, file }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().expect("room poisoned")
    }

    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.version.subscribe()
    }

    pub fn read<R>(&self, look: impl FnOnce(&State) -> R) -> R {
        look(&self.lock())
    }

    pub fn write<R>(&self, change: impl FnOnce(&mut State) -> R) -> R {
        let result = change(&mut self.lock());
        self.version.send_modify(|v| *v += 1);
        result
    }

    pub fn configure<R>(&self, change: impl FnOnce(&mut Saved) -> R) -> Result<R, String> {
        let mut state = self.lock();
        let result = change(&mut state.saved);
        let bytes = serde_json::to_vec_pretty(&state.saved).map_err(|e| e.to_string())?;
        let temporary = self.file.with_extension("tmp");
        std::fs::write(&temporary, bytes).and_then(|()| std::fs::rename(&temporary, &self.file)).map_err(|e| format!("Saving the room settings: {e}"))?;
        drop(state);
        self.version.send_modify(|v| *v += 1);
        Ok(result)
    }

    pub fn congregation_open(&self, key: &str) -> bool {
        self.read(|s| s.saved.congregation && !key.is_empty() && s.saved.key == key)
    }

    pub fn guest_open(&self, token: &str, now_ms: i64) -> Option<Guest> {
        self.read(|s| s.saved.guests.iter().find(|g| g.token == token && g.open(now_ms)).cloned())
    }

    pub fn summary(&self) -> Summary {
        self.read(State::summary)
    }
}

impl State {
    pub fn summary(&self) -> Summary {
        let latest = self.chat.latest_unread();
        Summary { unread: self.chat.unread(), uploads: self.inbox.count(), questions: self.audience.waiting(), last_id: latest.map_or(0, |m| m.id), last_message: latest.map(|m| (m.name.clone(), m.text.clone())) }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Summary {
    pub unread: usize,
    pub uploads: usize,
    pub questions: usize,
    pub last_id: u64,
    pub last_message: Option<(String, String)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_congregation_link_works_only_while_on_and_with_its_key() {
        let dir = tempfile::tempdir().unwrap();
        let room = Room::load(dir.path());
        let key = room.read(|s| s.saved.key.clone());
        assert_eq!(key.len(), 12);
        assert!(!room.congregation_open(&key), "off until the operator turns it on");
        room.configure(|s| s.congregation = true).unwrap();
        assert!(room.congregation_open(&key));
        assert!(!room.congregation_open("wrong") && !room.congregation_open(""));
        let again = Room::load(dir.path());
        assert!(again.congregation_open(&key), "settings survive a restart");
    }

    #[test]
    fn guest_links_open_only_while_valid() {
        let dir = tempfile::tempdir().unwrap();
        let room = Room::load(dir.path());
        room.configure(|s| s.guests.push(Guest::new("g".into(), "tok".into(), "Pastor", 1, 2, 0))).unwrap();
        assert!(room.guest_open("tok", 1).is_some());
        assert!(room.guest_open("nope", 1).is_none());
        assert!(room.guest_open("tok", 2 * 3_600_000).is_none());
    }

    #[test]
    fn a_change_wakes_the_watchers_and_the_summary_counts_what_waits() {
        let dir = tempfile::tempdir().unwrap();
        let room = Room::load(dir.path());
        let watcher = room.subscribe();
        room.write(|s| s.chat.from_device("a", "Choir", "Mic issue", 1)).unwrap();
        assert!(watcher.has_changed().unwrap());
        let summary = room.summary();
        assert_eq!((summary.unread, summary.uploads, summary.questions), (1, 0, 0));
        assert_eq!(summary.last_message, Some(("Choir".into(), "Mic issue".into())));
    }
}
