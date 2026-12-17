mod page;
mod prefixed;
mod serve;
mod tls;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use sha2::{Digest, Sha256};
use tokio::sync::watch;

pub use serve::{run, Status};
pub use tls::Identity as Certificate;

pub const SLOTS: usize = 4;
pub const DEFAULT_PORT: u16 = 8443;
pub const MAX_FRAME: usize = 768 * 1024;

pub type Sink = Arc<dyn Fn(&[u8]) + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sender {
    pub slot: usize,
    pub name: Option<String>,
    pub screen: bool,
}

struct Slot {
    sender: Option<(u64, String, bool)>,
    sink: Option<Sink>,
    wanted: watch::Sender<bool>,
}

pub struct Hub {
    key: String,
    slots: Mutex<Vec<Slot>>,
    next: Mutex<u64>,
    enabled: AtomicBool,
}

fn random_key() -> String {
    let mut bytes = [0u8; 12];
    getrandom::fill(&mut bytes).expect("the system random source is available");
    hex::encode(bytes)
}

impl Hub {
    pub fn new() -> Arc<Hub> {
        Arc::new(Hub {
            key: random_key(),
            slots: Mutex::new((0..SLOTS).map(|_| Slot { sender: None, sink: None, wanted: watch::channel(false).0 }).collect()),
            next: Mutex::new(1),
            enabled: AtomicBool::new(false),
        })
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn allows(&self, key: &str) -> bool {
        Sha256::digest(key.as_bytes()) == Sha256::digest(self.key.as_bytes())
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Release);
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::Acquire)
    }

    pub fn senders(&self) -> Vec<Sender> {
        let slots = self.slots.lock().expect("live slots poisoned");
        slots.iter().enumerate().map(|(i, s)| Sender { slot: i + 1, name: s.sender.as_ref().map(|(_, n, _)| n.clone()), screen: s.sender.as_ref().is_some_and(|(.., screen)| *screen) }).collect()
    }

    pub fn watch(&self, slot: usize) -> Option<(watch::Receiver<bool>, Option<Sink>)> {
        let slots = self.slots.lock().expect("live slots poisoned");
        let slot = slots.get(slot.checked_sub(1)?)?;
        Some((slot.wanted.subscribe(), slot.sink.clone()))
    }

    pub fn attach(&self, slot: usize, sink: Sink) {
        let mut slots = self.slots.lock().expect("live slots poisoned");
        if let Some(entry) = slot.checked_sub(1).and_then(|i| slots.get_mut(i)) {
            entry.sink = Some(sink);
            entry.wanted.send_replace(true);
        }
    }

    pub fn detach(&self, slot: usize) {
        let mut slots = self.slots.lock().expect("live slots poisoned");
        if let Some(entry) = slot.checked_sub(1).and_then(|i| slots.get_mut(i)) {
            entry.sink = None;
            entry.wanted.send_replace(false);
        }
    }

    pub fn join(&self, slot: usize, name: String, screen: bool) -> Option<u64> {
        let mut slots = self.slots.lock().expect("live slots poisoned");
        let entry = slots.get_mut(slot.checked_sub(1)?)?;
        let mut next = self.next.lock().expect("live counter poisoned");
        let id = *next;
        *next += 1;
        entry.sender = Some((id, name, screen));
        Some(id)
    }

    pub fn leave(&self, slot: usize, id: u64) {
        let mut slots = self.slots.lock().expect("live slots poisoned");
        if let Some(entry) = slot.checked_sub(1).and_then(|i| slots.get_mut(i)) {
            if entry.sender.as_ref().is_some_and(|(current, ..)| *current == id) {
                entry.sender = None;
            }
        }
    }

    pub fn current(&self, slot: usize, id: u64) -> bool {
        let slots = self.slots.lock().expect("live slots poisoned");
        slot.checked_sub(1).and_then(|i| slots.get(i)).is_some_and(|s| s.sender.as_ref().is_some_and(|(current, ..)| *current == id))
    }

    pub fn deliver(&self, slot: usize, bytes: &[u8]) {
        let sink = self.slots.lock().expect("live slots poisoned").get(slot.wrapping_sub(1)).and_then(|s| s.sink.clone());
        if let Some(sink) = sink {
            sink(bytes);
        }
    }
}

#[cfg(test)]
mod tests;
