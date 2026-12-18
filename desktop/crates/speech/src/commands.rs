use protocol::InputAction;

use crate::numbers::{normalize, parse};
use crate::text::distance;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spoken {
    Action(InputAction),
    Verse(u16),
}

const SAFE: [(&str, InputAction); 8] = [
    ("next slide", InputAction::Next),
    ("next verse", InputAction::Next),
    ("next line", InputAction::Next),
    ("previous slide", InputAction::Previous),
    ("previous verse", InputAction::Previous),
    ("previous line", InputAction::Previous),
    ("next song", InputAction::NextItem),
    ("previous song", InputAction::PreviousItem),
];

const WAKE: [(&str, InputAction); 20] = [
    ("next", InputAction::Next),
    ("previous", InputAction::Previous),
    ("go back", InputAction::Previous),
    ("black", InputAction::Black),
    ("black screen", InputAction::Black),
    ("go black", InputAction::Black),
    ("clear", InputAction::Clear),
    ("clear screen", InputAction::Clear),
    ("clear text", InputAction::Clear),
    ("clear all", InputAction::ClearAll),
    ("logo", InputAction::Logo),
    ("show logo", InputAction::Logo),
    ("live", InputAction::Live),
    ("go live", InputAction::Live),
    ("show text", InputAction::Live),
    ("restore", InputAction::RestoreClears),
    ("freeze", InputAction::Freeze),
    ("freeze screen", InputAction::Freeze),
    ("play", InputAction::PlayPause),
    ("pause", InputAction::PlayPause),
];

fn is_wake(word: &str, wake: &str) -> bool {
    let wake = wake.trim().to_lowercase();
    !wake.is_empty() && (word == wake || (wake.chars().count() >= 4 && distance(word, &wake) <= 1))
}

fn verse_number(words: &[String]) -> Option<u16> {
    match words {
        [verse, n] | [verse, _, n] if verse == "verse" && !n.is_empty() => n.parse::<u16>().ok().filter(|n| (1..=176).contains(n)),
        [go, to, verse, n] if go == "go" && to == "to" && verse == "verse" => n.parse::<u16>().ok().filter(|n| (1..=176).contains(n)),
        _ => None,
    }
}

pub fn recognise(text: &str, wake: &str) -> Option<Spoken> {
    let mut words = normalize(text);
    if words.is_empty() || words.len() > 5 {
        return None;
    }
    let woke = words.first().is_some_and(|w| is_wake(w, wake));
    if woke {
        words.remove(0);
        if words.first().is_some_and(|w| w == "hey") {
            words.remove(0);
        }
    } else if words.first().is_some_and(|w| w == "hey") && words.get(1).is_some_and(|w| is_wake(w, wake)) {
        words.drain(..2);
        return recognise_after_wake(&words);
    }
    if woke {
        return recognise_after_wake(&words);
    }
    let phrase = words.join(" ");
    if let Some((_, action)) = SAFE.iter().find(|(p, _)| *p == phrase) {
        return Some(Spoken::Action(*action));
    }
    verse_number(&words).map(Spoken::Verse)
}

fn recognise_after_wake(words: &[String]) -> Option<Spoken> {
    let phrase = words.join(" ");
    if let Some((_, action)) = SAFE.iter().chain(WAKE.iter()).find(|(p, _)| *p == phrase) {
        return Some(Spoken::Action(*action));
    }
    verse_number(words).map(Spoken::Verse)
}

pub fn lone_number(text: &str) -> Option<u32> {
    parse(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAKE_WORD: &str = "palto";

    fn say(text: &str) -> Option<Spoken> {
        recognise(text, WAKE_WORD)
    }

    #[test]
    fn navigation_phrases_work_without_the_wake_word() {
        assert_eq!(say("Next verse."), Some(Spoken::Action(InputAction::Next)));
        assert_eq!(say("previous slide"), Some(Spoken::Action(InputAction::Previous)));
        assert_eq!(say("next song"), Some(Spoken::Action(InputAction::NextItem)));
    }

    #[test]
    fn screen_changes_need_the_wake_word() {
        assert_eq!(say("black screen"), None);
        assert_eq!(say("clear"), None);
        assert_eq!(say("next"), None);
        assert_eq!(say("Palto, black screen"), Some(Spoken::Action(InputAction::Black)));
        assert_eq!(say("hey palto clear all"), Some(Spoken::Action(InputAction::ClearAll)));
        assert_eq!(say("Pelto freeze"), Some(Spoken::Action(InputAction::Freeze)));
        assert_eq!(say("palto next"), Some(Spoken::Action(InputAction::Next)));
    }

    #[test]
    fn verse_jumps_take_digits_or_words() {
        assert_eq!(say("go to verse twelve"), Some(Spoken::Verse(12)));
        assert_eq!(say("verse 5"), Some(Spoken::Verse(5)));
        assert_eq!(say("palto verse 7"), Some(Spoken::Verse(7)));
        assert_eq!(say("verse 500"), None);
    }

    #[test]
    fn sermon_sentences_never_match() {
        assert_eq!(say("and the next verse says that we should clear our hearts"), None);
        assert_eq!(say("we will go black and white on this"), None);
        assert_eq!(say("in the next verse we see"), None);
        assert_eq!(say(""), None);
    }

    #[test]
    fn a_blank_wake_word_turns_the_wake_form_off() {
        assert_eq!(recognise("palto black", ""), None);
    }

    #[test]
    fn a_lone_spoken_number_is_read() {
        assert_eq!(lone_number("five"), Some(5));
    }
}
