use std::collections::{HashMap, VecDeque};

use serde::Serialize;

pub const MAX_MESSAGES: usize = 200;
pub const MAX_TEXT: usize = 300;
const PER_MINUTE: usize = 20;
const MINUTE_MS: i64 = 60_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Message {
    pub id: u64,
    pub device: String,
    pub name: String,
    pub from_operator: bool,
    pub text: String,
    pub at_ms: i64,
    pub read: bool,
    pub seen: bool,
}

#[derive(Default)]
pub struct Chat {
    messages: VecDeque<Message>,
    next: u64,
    recent: HashMap<String, VecDeque<i64>>,
}

fn clean(text: &str) -> Result<String, String> {
    let text: String = text.trim().chars().filter(|c| !c.is_control() || *c == '\n').take(MAX_TEXT).collect();
    if text.trim().is_empty() {
        return Err("Write a message first".into());
    }
    Ok(text)
}

impl Chat {
    fn push(&mut self, mut message: Message) -> Message {
        self.next += 1;
        message.id = self.next;
        self.messages.push_back(message.clone());
        while self.messages.len() > MAX_MESSAGES {
            self.messages.pop_front();
        }
        message
    }

    pub fn from_device(&mut self, device: &str, name: &str, text: &str, now_ms: i64) -> Result<Message, String> {
        let text = clean(text)?;
        let recent = self.recent.entry(device.to_string()).or_default();
        while recent.front().is_some_and(|at| now_ms - at > MINUTE_MS) {
            recent.pop_front();
        }
        if recent.len() >= PER_MINUTE {
            return Err("Too many messages in a minute. Wait a moment.".into());
        }
        recent.push_back(now_ms);
        Ok(self.push(Message { id: 0, device: device.into(), name: name.into(), from_operator: false, text, at_ms: now_ms, read: false, seen: false }))
    }

    pub fn from_operator(&mut self, to: Option<&str>, text: &str, now_ms: i64) -> Result<Message, String> {
        let text = clean(text)?;
        Ok(self.push(Message { id: 0, device: to.unwrap_or_default().into(), name: String::new(), from_operator: true, text, at_ms: now_ms, read: true, seen: false }))
    }

    pub fn read_all(&mut self) -> bool {
        let mut changed = false;
        for message in self.messages.iter_mut().filter(|m| !m.from_operator && !m.read) {
            message.read = true;
            changed = true;
        }
        changed
    }

    pub fn unread(&self) -> usize {
        self.messages.iter().filter(|m| !m.from_operator && !m.read).count()
    }

    pub fn latest_unread(&self) -> Option<&Message> {
        self.messages.iter().rev().find(|m| !m.from_operator && !m.read)
    }

    pub fn mark_seen(&mut self, device: &str, upto: u64) -> bool {
        let mut changed = false;
        for message in self.messages.iter_mut().filter(|m| m.from_operator && !m.seen && m.id <= upto && (m.device.is_empty() || m.device == device)) {
            message.seen = true;
            changed = true;
        }
        changed
    }

    pub fn all(&self) -> Vec<Message> {
        self.messages.iter().cloned().collect()
    }

    pub fn for_device(&self, device: &str) -> Vec<Message> {
        self.messages.iter().filter(|m| if m.from_operator { m.device.is_empty() || m.device == device } else { m.device == device }).cloned().collect()
    }

    pub fn forget_device(&mut self, device: &str) {
        self.recent.remove(device);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phone_message_is_unread_until_the_operator_reads_it() {
        let mut chat = Chat::default();
        let sent = chat.from_device("a", "Choir", "  Mic issue  ", 10).unwrap();
        assert_eq!((sent.text.as_str(), sent.read), ("Mic issue", false));
        assert_eq!(chat.unread(), 1);
        assert_eq!(chat.latest_unread().unwrap().id, sent.id);
        assert!(chat.read_all());
        assert_eq!(chat.unread(), 0);
        assert!(!chat.read_all());
    }

    #[test]
    fn replies_reach_one_phone_or_all_and_can_be_marked_seen() {
        let mut chat = Chat::default();
        chat.from_device("a", "A", "hi", 1).unwrap();
        let one = chat.from_operator(Some("a"), "ok", 2).unwrap();
        let all = chat.from_operator(None, "ten minutes", 3).unwrap();
        assert_eq!(chat.for_device("a").len(), 3);
        assert_eq!(chat.for_device("b").iter().map(|m| m.id).collect::<Vec<_>>(), vec![all.id]);
        assert!(chat.mark_seen("b", one.id.max(all.id)));
        let seen: Vec<_> = chat.all().into_iter().filter(|m| m.seen).map(|m| m.id).collect();
        assert_eq!(seen, vec![all.id]);
    }

    #[test]
    fn empty_text_is_refused_and_a_flood_is_slowed() {
        let mut chat = Chat::default();
        assert!(chat.from_device("a", "A", "   ", 0).is_err());
        for n in 0..PER_MINUTE {
            chat.from_device("a", "A", "x", n as i64).unwrap();
        }
        assert!(chat.from_device("a", "A", "x", 100).is_err());
        assert!(chat.from_device("a", "A", "x", 100 + MINUTE_MS).is_ok());
        assert!(chat.from_device("b", "B", "x", 100).is_ok());
    }

    #[test]
    fn only_the_latest_messages_are_kept() {
        let mut chat = Chat::default();
        for n in 0..MAX_MESSAGES + 5 {
            chat.from_operator(None, "x", n as i64).unwrap();
        }
        assert_eq!(chat.all().len(), MAX_MESSAGES);
        assert_eq!(chat.all()[0].id, 6);
    }
}
