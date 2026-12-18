use std::collections::VecDeque;

use crate::text::words;

const TAIL: usize = 6;
const MIN_MATCH: usize = 3;
const NEEDED: f32 = 0.6;
const CLEAR_WIN: f32 = 0.25;
const SURE: f32 = 0.85;
const KEEP_MS: i64 = 15_000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    pub index: usize,
    pub score: f32,
}

#[derive(Default)]
pub struct Follower {
    slides: Vec<Vec<String>>,
    current: usize,
    heard: VecDeque<(String, i64)>,
    candidate: Option<usize>,
}

fn longest_run(heard: &[String], slide: &[String]) -> usize {
    let mut table = vec![0usize; slide.len() + 1];
    for word in heard {
        let mut diagonal = 0;
        for (j, other) in slide.iter().enumerate() {
            let above = table[j + 1];
            table[j + 1] = if word == other { diagonal + 1 } else { table[j + 1].max(table[j]) };
            diagonal = above;
        }
    }
    table[slide.len()]
}

impl Follower {
    pub fn set(&mut self, slides: &[String], current: usize) {
        let next: Vec<Vec<String>> = slides.iter().map(|s| words(s)).collect();
        if next != self.slides {
            self.heard.clear();
        }
        self.slides = next;
        self.current = current.min(self.slides.len().saturating_sub(1));
        self.candidate = None;
    }

    pub fn moved_to(&mut self, index: usize) {
        self.current = index;
        self.candidate = None;
    }

    pub fn clear(&mut self) {
        self.slides.clear();
        self.heard.clear();
        self.candidate = None;
    }

    fn score(&self, index: usize, tail: &[String]) -> f32 {
        let slide = &self.slides[index];
        let run = longest_run(tail, slide);
        if run < MIN_MATCH.min(slide.len()) {
            return 0.0;
        }
        run as f32 / tail.len().min(slide.len()).max(1) as f32
    }

    pub fn hear(&mut self, text: &str, now_ms: i64) -> Option<Move> {
        if self.slides.is_empty() {
            return None;
        }
        self.heard.retain(|(_, at)| now_ms - at < KEEP_MS);
        for word in words(text) {
            self.heard.push_back((word, now_ms));
        }
        let all: Vec<String> = self.heard.iter().map(|(w, _)| w.clone()).collect();
        let tail = &all[all.len().saturating_sub(TAIL)..];
        if tail.len() < MIN_MATCH {
            return None;
        }
        let here = self.score(self.current, tail);
        let mut best: Option<(usize, f32)> = None;
        for index in 0..self.slides.len() {
            if index == self.current {
                continue;
            }
            let score = self.score(index, tail);
            let better = match best {
                None => true,
                Some((at, top)) => score > top + 0.001 || ((score - top).abs() <= 0.001 && forward(self.current, index, self.slides.len()) < forward(self.current, at, self.slides.len())),
            };
            if better {
                best = Some((index, score));
            }
        }
        let (index, score) = best?;
        let backward = index < self.current;
        let needed = if backward { SURE } else { NEEDED };
        if score < needed || score < here + CLEAR_WIN || (backward && tail.len() < TAIL) {
            self.candidate = None;
            return None;
        }
        if score >= SURE || self.candidate == Some(index) {
            self.candidate = None;
            self.current = index;
            self.heard.clear();
            return Some(Move { index, score });
        }
        self.candidate = Some(index);
        None
    }
}

fn forward(from: usize, to: usize, len: usize) -> usize {
    (to + len - from) % len
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song() -> Vec<String> {
        [
            "Amazing grace how sweet the sound\nThat saved a wretch like me",
            "I once was lost but now am found\nWas blind but now I see",
            "Twas grace that taught my heart to fear\nAnd grace my fears relieved",
            "Amazing grace how sweet the sound\nThat saved a wretch like me",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    }

    fn follower(at: usize) -> Follower {
        let mut f = Follower::default();
        f.set(&song(), at);
        f
    }

    #[test]
    fn singing_the_current_slide_stays_put() {
        let mut f = follower(0);
        assert_eq!(f.hear("amazing grace how sweet the sound that saved a wretch like me", 0), None);
    }

    #[test]
    fn the_next_slide_is_followed_once_it_is_clearly_being_sung() {
        let mut f = follower(0);
        assert_eq!(f.hear("that saved a wretch like me", 0), None);
        let moved = f.hear("I once was lost but now am found", 3_000).expect("moves");
        assert_eq!(moved.index, 1);
    }

    #[test]
    fn a_repeated_chorus_goes_to_the_nearest_slide_after_this_one() {
        let mut f = follower(2);
        let moved = f.hear("amazing grace how sweet the sound that saved a wretch", 0).expect("moves");
        assert_eq!(moved.index, 3);
    }

    #[test]
    fn going_back_needs_certainty() {
        let mut f = follower(2);
        assert_eq!(f.hear("once was lost", 0), None);
        let mut f = follower(2);
        let back = f.hear("I once was lost but now am found was blind but now I see", 0);
        assert_eq!(back.map(|m| m.index), Some(1));
    }

    #[test]
    fn mumbling_and_unrelated_words_do_nothing() {
        let mut f = follower(0);
        assert_eq!(f.hear("good morning everyone please be seated", 0), None);
        assert_eq!(f.hear("la la la", 1_000), None);
    }

    #[test]
    fn old_words_expire() {
        let mut f = follower(0);
        f.hear("I once was lost", 0);
        assert_eq!(f.hear("but now am", 40_000), None);
    }

    #[test]
    fn a_new_song_forgets_what_was_heard() {
        let mut f = follower(0);
        f.hear("I once was lost", 0);
        f.set(&["Other words entirely here".into(), "I once was lost but now am found".into()], 0);
        assert_eq!(f.hear("but now", 1_000), None);
    }
}
