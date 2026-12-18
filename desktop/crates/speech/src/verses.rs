use bible::{book, book_keys, format_reference, normalize_book, parse_reference};

use crate::numbers::normalize;
use crate::text::distance;

const MISHEARD: [(&str, &str); 6] = [("travers", "proverbs"), ("proverb", "proverbs"), ("revelations", "revelation"), ("psalms", "psalm"), ("song of songs", "song of solomon"), ("philemon", "philemon")];
const LONGEST_NAME: usize = 4;

#[derive(Debug, Clone, PartialEq)]
pub struct Heard {
    pub reference: String,
    pub confidence: f32,
    pub complete: bool,
}

fn exact(name: &str) -> Option<u8> {
    let key = normalize_book(name);
    let letters = key.chars().filter(|c| c.is_alphabetic()).count();
    if letters < 3 {
        return None;
    }
    book_keys().iter().find(|(k, _)| *k == key).map(|(_, b)| *b)
}

fn fuzzy(name: &str) -> Option<u8> {
    let key = normalize_book(name);
    if let Some((_, fixed)) = MISHEARD.iter().find(|(heard, _)| *heard == key) {
        return exact(fixed);
    }
    if key.chars().count() < 6 || key.contains(' ') {
        return None;
    }
    let allowed = if key.chars().count() >= 9 { 2 } else { 1 };
    let mut best: Option<(usize, u8)> = None;
    for (candidate, index) in book_keys().iter().filter(|(k, _)| !k.contains(' ') && k.chars().count() >= 6) {
        let d = distance(&key, candidate);
        if d <= allowed && best.is_none_or(|(b, _)| d < b) {
            best = Some((d, *index));
        }
    }
    best.map(|(_, i)| i)
}

fn find_book(tokens: &[String], at: usize) -> Option<(u8, usize, bool)> {
    for len in (1..=LONGEST_NAME.min(tokens.len() - at)).rev() {
        let name = tokens[at..at + len].join(" ");
        if tokens[at..at + len].iter().any(|t| matches!(t.as_str(), "verse" | "chapter" | "to")) {
            continue;
        }
        if let Some(index) = exact(&name) {
            return Some((index, len, false));
        }
    }
    for len in (1..=2.min(tokens.len() - at)).rev() {
        if let Some(index) = fuzzy(&tokens[at..at + len].join(" ")) {
            return Some((index, len, true));
        }
    }
    None
}

fn number(tokens: &[String], at: usize) -> Option<u16> {
    tokens.get(at)?.parse::<u16>().ok().filter(|n| (1..=176).contains(n))
}

fn read(tokens: &[String], book_index: u8, mut at: usize) -> Option<(String, f32, bool)> {
    let info = book(book_index)?;
    let mut marked = false;
    if tokens.get(at).is_some_and(|t| t == "chapter") {
        marked = true;
        at += 1;
    }
    let (chapter, verse_first) = match number(tokens, at) {
        Some(n) if info.single_chapter() && tokens.get(at - 1).is_some_and(|t| t == "verse") => (1, Some(n)),
        Some(n) => {
            at += 1;
            (n, None)
        }
        None if info.single_chapter() && tokens.get(at).is_some_and(|t| t == "verse") && number(tokens, at + 1).is_some() => (1, None),
        None => return None,
    };
    let mut verse = verse_first;
    if verse.is_none() {
        if tokens.get(at).is_some_and(|t| t == "verse") {
            marked = true;
            at += 1;
            verse = number(tokens, at);
        } else if info.single_chapter() && chapter != 1 {
            verse = Some(chapter);
        } else {
            verse = number(tokens, at);
        }
        if verse.is_some() && !(info.single_chapter() && chapter != 1 && !marked) {
            at += 1;
        }
    }
    let name = info.en.clone();
    let Some(first) = verse else {
        let text = format!("{name} {chapter}");
        return parse_reference(&text).ok().map(|spans| (format_reference(&spans, "en"), 0.45, false));
    };
    let mut text = if info.single_chapter() { format!("{name} {first}") } else { format!("{name} {chapter}:{first}") };
    if tokens.get(at).is_some_and(|t| t == "to") {
        if let Some(last) = number(tokens, at + 1).filter(|l| *l > first) {
            text.push_str(&format!("-{last}"));
        }
    }
    let spans = parse_reference(&text).ok()?;
    Some((format_reference(&spans, "en"), if marked { 0.95 } else { 0.85 }, true))
}

pub fn detect(text: &str) -> Vec<Heard> {
    let tokens = normalize(text);
    let mut found: Vec<Heard> = Vec::new();
    let mut at = 0;
    while at < tokens.len() {
        match find_book(&tokens, at).and_then(|(index, len, guessed)| read(&tokens, index, at + len).map(|r| (r, len, guessed))) {
            Some(((reference, confidence, complete), len, guessed)) => {
                let confidence = if guessed { (confidence - 0.2f32).max(0.3) } else { confidence };
                if !found.iter().any(|h| h.reference == reference) {
                    found.push(Heard { reference, confidence, complete });
                }
                at += len;
            }
            None => at += 1,
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(text: &str) -> Heard {
        let found = detect(text);
        assert_eq!(found.len(), 1, "{text}: {found:?}");
        found.into_iter().next().unwrap()
    }

    #[test]
    fn written_and_spoken_references_agree() {
        assert_eq!(one("Turn with me to John 3:16").reference, "John 3:16");
        assert_eq!(one("turn to John chapter three verse sixteen").reference, "John 3:16");
        assert_eq!(one("john three sixteen").reference, "John 3:16");
        assert_eq!(one("let us read first Corinthians thirteen verses four to seven").reference, "1 Corinthians 13:4–7");
        assert_eq!(one("Psalm one hundred nineteen verse 105").reference, "Psalms 119:105");
    }

    #[test]
    fn explicit_verse_words_are_more_certain_than_two_numbers() {
        assert!(one("John chapter 3 verse 16").confidence > one("John 3 16").confidence);
        assert!(one("John 3 16").complete);
    }

    #[test]
    fn a_chapter_alone_is_a_weak_guess() {
        let heard = one("open your Bibles to Genesis chapter one");
        assert_eq!((heard.reference.as_str(), heard.complete), ("Genesis 1", false));
        assert!(heard.confidence < 0.5);
    }

    #[test]
    fn mishearings_of_book_names_cost_confidence() {
        let heard = one("Travers 29 verse 13");
        assert_eq!(heard.reference, "Proverbs 29:13");
        assert!(heard.confidence < 0.8);
        assert_eq!(one("Revelations 21 verse 4").reference, "Revelation 21:4");
    }

    #[test]
    fn ordinary_sentences_are_ignored() {
        assert!(detect("mark my words, job is never done").is_empty());
        assert!(detect("we had three hundred people and acts of kindness").is_empty());
        assert!(detect("John said hello to Ruth").is_empty());
    }

    #[test]
    fn single_chapter_books_take_a_verse_directly() {
        assert_eq!(one("Jude verse 5").reference, "Jude 5");
        assert_eq!(one("Jude 24").reference, "Jude 24");
    }

    #[test]
    fn impossible_references_are_dropped() {
        assert!(detect("John 99 verse 1").is_empty());
    }

    #[test]
    fn two_references_in_one_breath_are_both_found() {
        let found = detect("compare Romans 8:28 with Genesis 50:20");
        assert_eq!(found.iter().map(|h| h.reference.as_str()).collect::<Vec<_>>(), ["Romans 8:28", "Genesis 50:20"]);
    }
}
