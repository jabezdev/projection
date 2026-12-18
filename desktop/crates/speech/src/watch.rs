use crate::verses::{detect, Heard};

const JOIN_MS: i64 = 6_000;
const REPEAT_MS: i64 = 20_000;
const MAX_REMEMBERED: usize = 16;

#[derive(Default)]
pub struct VerseWatch {
    previous: Option<(String, i64)>,
    shown: Vec<(String, i64)>,
}

impl VerseWatch {
    pub fn hear(&mut self, text: &str, now_ms: i64) -> Vec<Heard> {
        self.shown.retain(|(_, at)| now_ms - at < REPEAT_MS);
        let joined = match &self.previous {
            Some((before, at)) if now_ms - at < JOIN_MS => format!("{before} {text}"),
            _ => text.to_string(),
        };
        self.previous = Some((text.to_string(), now_ms));
        let mut fresh = Vec::new();
        for heard in detect(&joined) {
            if self.shown.iter().any(|(reference, _)| *reference == heard.reference) {
                continue;
            }
            if self.shown.len() < MAX_REMEMBERED {
                self.shown.push((heard.reference.clone(), now_ms));
            }
            fresh.push(heard);
        }
        fresh
    }

    pub fn forget(&mut self) {
        self.previous = None;
        self.shown.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_split_by_a_pause_is_put_back_together() {
        let mut watch = VerseWatch::default();
        let first = watch.hear("turn with me to John chapter 3", 0);
        assert_eq!(first[0].reference, "John 3");
        let second = watch.hear("verse 16", 2_000);
        assert_eq!(second[0].reference, "John 3:16");
    }

    #[test]
    fn the_same_reference_is_not_repeated_within_twenty_seconds() {
        let mut watch = VerseWatch::default();
        assert_eq!(watch.hear("John 3:16", 0).len(), 1);
        assert!(watch.hear("John 3:16 again", 10_000).is_empty());
        assert_eq!(watch.hear("John 3:16 once more", 40_000).len(), 1);
    }

    #[test]
    fn old_speech_is_not_joined_to_new_speech() {
        let mut watch = VerseWatch::default();
        watch.hear("turn to John chapter 3", 0);
        assert!(watch.hear("verse 16", 30_000).is_empty());
    }

    #[test]
    fn forgetting_allows_the_same_reference_again() {
        let mut watch = VerseWatch::default();
        watch.hear("Romans 8:28", 0);
        watch.forget();
        assert_eq!(watch.hear("Romans 8:28", 1_000).len(), 1);
    }
}
