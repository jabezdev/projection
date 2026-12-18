use std::collections::VecDeque;

const NOISE: [&str; 6] = ["you", "thanks for watching", "thank you for watching", "subscribe to my channel", "please subscribe", "subtitles by the amara org community"];
const MAX_REPEAT: usize = 4;

fn strip_sounds(text: &str) -> String {
    let mut out = String::new();
    let mut depth = 0u32;
    for c in text.chars() {
        match c {
            '[' | '(' | '♪' | '*' => depth += 1,
            ']' | ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

fn collapse_repeats(words: Vec<&str>) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    let mut run = 0;
    for word in words {
        if out.last().is_some_and(|last| last.eq_ignore_ascii_case(word)) {
            run += 1;
            if run >= MAX_REPEAT {
                continue;
            }
        } else {
            run = 0;
        }
        out.push(word);
    }
    out
}

fn replace_word(text: &str, from: &str, to: &str) -> String {
    text.split(' ')
        .map(|word| {
            let core = word.trim_matches(|c: char| !c.is_alphanumeric());
            if core.eq_ignore_ascii_case(from) {
                word.replacen(core, to, 1)
            } else {
                word.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn clean(text: &str, glossary: &[(String, String)]) -> Option<String> {
    let plain = strip_sounds(text);
    let joined = collapse_repeats(plain.split_whitespace().collect()).join(" ");
    let bare: String = joined.chars().filter(|c| c.is_alphanumeric() || c.is_whitespace()).collect::<String>().to_lowercase();
    if bare.trim().is_empty() || NOISE.contains(&bare.trim()) {
        return None;
    }
    let mut out = joined;
    for (from, to) in glossary.iter().filter(|(from, _)| !from.trim().is_empty()) {
        out = replace_word(&out, from.trim(), to.trim());
    }
    Some(out)
}

pub fn parse_glossary(text: &str) -> Vec<(String, String)> {
    text.lines().filter_map(|line| line.split_once('=')).map(|(a, b)| (a.trim().to_string(), b.trim().to_string())).filter(|(a, _)| !a.is_empty()).collect()
}

pub struct Board {
    lines: VecDeque<String>,
    open: String,
    width: usize,
    rows: usize,
    hold_ms: i64,
    last_ms: i64,
}

impl Board {
    pub fn new(width: usize, rows: usize, hold_ms: i64) -> Self {
        Self { lines: VecDeque::new(), open: String::new(), width: width.max(10), rows: rows.max(1), hold_ms, last_ms: 0 }
    }

    pub fn push(&mut self, text: &str, now_ms: i64) {
        self.last_ms = now_ms;
        for word in text.split_whitespace() {
            let needed = if self.open.is_empty() { word.chars().count() } else { self.open.chars().count() + 1 + word.chars().count() };
            if needed > self.width && !self.open.is_empty() {
                self.lines.push_back(std::mem::take(&mut self.open));
            }
            if !self.open.is_empty() {
                self.open.push(' ');
            }
            self.open.push_str(word);
        }
        while self.lines.len() + 1 > self.rows {
            self.lines.pop_front();
        }
    }

    pub fn show(&self, now_ms: i64) -> String {
        if now_ms - self.last_ms >= self.hold_ms {
            return String::new();
        }
        self.lines.iter().map(String::as_str).chain(Some(self.open.as_str()).filter(|l| !l.is_empty())).collect::<Vec<_>>().join("\n")
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.open.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sounds_and_silence_hallucinations_are_dropped() {
        assert_eq!(clean("[BLANK_AUDIO]", &[]), None);
        assert_eq!(clean("(applause) ♪ la ♪", &[]), None);
        assert_eq!(clean("Thanks for watching!", &[]), None);
        assert_eq!(clean("You", &[]), None);
        assert_eq!(clean("[Music] Welcome, everyone", &[]).as_deref(), Some("Welcome, everyone"));
    }

    #[test]
    fn stuck_repeats_are_cut_short() {
        assert_eq!(clean("amen amen amen amen amen amen amen", &[]).as_deref(), Some("amen amen amen amen"));
    }

    #[test]
    fn the_glossary_fixes_names_and_keeps_punctuation() {
        let glossary = parse_glossary("palto = PALTO\ngrace church=Grace Church\nbad line");
        assert_eq!(glossary.len(), 2);
        assert_eq!(clean("welcome to palto, today", &glossary).as_deref(), Some("welcome to PALTO, today"));
    }

    #[test]
    fn lines_wrap_and_scroll_like_broadcast_captions() {
        let mut board = Board::new(20, 2, 5_000);
        board.push("the quick brown fox jumps over the lazy dog", 0);
        assert_eq!(board.show(1_000), "jumps over the lazy\ndog");
        board.push("and then some more words", 2_000);
        assert_eq!(board.show(2_500).lines().count(), 2);
    }

    #[test]
    fn captions_fade_after_the_hold_time() {
        let mut board = Board::new(30, 2, 4_000);
        board.push("hello there", 1_000);
        assert_eq!(board.show(4_000), "hello there");
        assert_eq!(board.show(5_000), "");
    }

    #[test]
    fn clearing_empties_the_board() {
        let mut board = Board::new(30, 2, 4_000);
        board.push("hello", 0);
        board.clear();
        assert_eq!(board.show(1), "");
    }
}
