use serde::{Deserialize, Serialize};

use super::split_slides;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChordMark {
    pub slide: u32,
    pub line: u32,
    pub column: u32,
    pub chord: String,
}

pub fn is_chord(token: &str) -> bool {
    let raw = token.trim();
    if raw.is_empty() || raw.len() > 24 || raw.contains(char::is_whitespace) {
        return false;
    }
    if matches!(raw, "N.C." | "NC" | "n.c.") {
        return true;
    }
    let (main, bass) = match raw.split_once('/') {
        Some((left, right)) if is_root_only(right) => (left, Some(right)),
        Some(_) => (raw, None),
        None => (raw, None),
    };
    if bass.is_some() && main.is_empty() {
        return false;
    }
    is_chord_body(main)
}

fn is_root_only(text: &str) -> bool {
    let mut chars = text.chars();
    let Some(root) = chars.next() else { return false };
    if !matches!(root, 'A'..='H') {
        return false;
    }
    match chars.next() {
        None => true,
        Some('#' | 'b' | '♯' | '♭') => chars.next().is_none(),
        Some(_) => false,
    }
}

fn is_chord_body(text: &str) -> bool {
    let mut chars = text.chars().peekable();
    let Some(root) = chars.next() else { return false };
    if !matches!(root, 'A'..='H') {
        return false;
    }
    if matches!(chars.peek(), Some('#' | 'b' | '♯' | '♭')) {
        chars.next();
    }
    let rest: String = chars.collect();
    if rest.is_empty() {
        return true;
    }
    let rest = rest.as_str();
    let mut idx = 0;
    let tokens = [
        "maj", "min", "dim", "aug", "sus", "add", "dom", "no", "m", "M", "°", "ø", "+", "-",
        "13", "11", "9", "7", "6", "5", "4", "2",
        "b5", "#5", "b9", "#9", "#11", "b13", "♭5", "♯5", "♭9", "♯9", "♯11", "♭13",
        "(no3)", "(no5)", "(add9)", "(b5)", "(#5)", "(b9)", "(#9)", "/9", "/6",
    ];
    while idx < rest.len() {
        let slice = &rest[idx..];
        if let Some(matched) = tokens.iter().find(|t| slice.starts_with(**t)) {
            idx += matched.len();
        } else {
            return false;
        }
    }
    true
}

pub fn strip_chords(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        if ch == '[' {
            let rest = &text[i + 1..];
            if let Some(close) = rest.find(']') {
                let inside = &rest[..close];
                if is_chord(inside) {
                    let end = i + 1 + close;
                    while let Some(&(j, _)) = chars.peek() {
                        if j <= end {
                            chars.next();
                        } else {
                            break;
                        }
                    }
                    continue;
                }
            }
        }
        out.push(ch);
    }
    out
}

pub fn parse_inline_chords(lyrics: &str) -> (String, Vec<ChordMark>) {
    let slides = split_slides(lyrics);
    let mut clean_slides = Vec::with_capacity(slides.len());
    let mut marks = Vec::new();
    for (slide_index, slide) in slides.iter().enumerate() {
        let mut clean_lines = Vec::new();
        for (line_index, line) in slide.lines().enumerate() {
            let (clean, line_marks) = parse_line_chords(line, slide_index as u32, line_index as u32);
            clean_lines.push(clean);
            marks.extend(line_marks);
        }
        clean_slides.push(clean_lines.join("\n"));
    }
    (clean_slides.join("\n\n"), marks)
}

fn parse_line_chords(line: &str, slide: u32, line_index: u32) -> (String, Vec<ChordMark>) {
    let mut clean = String::with_capacity(line.len());
    let mut marks = Vec::new();
    let mut col = 0u32;
    let mut chars = line.char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        if ch == '[' {
            let rest = &line[i + 1..];
            if let Some(close) = rest.find(']') {
                let inside = rest[..close].trim();
                if is_chord(inside) {
                    marks.push(ChordMark { slide, line: line_index, column: col, chord: inside.to_string() });
                    let end = i + 1 + close;
                    while let Some(&(j, _)) = chars.peek() {
                        if j <= end {
                            chars.next();
                        } else {
                            break;
                        }
                    }
                    continue;
                }
            }
        }
        clean.push(ch);
        col += 1;
    }
    (clean, marks)
}

pub fn format_inline_chords(lyrics: &str, chords: &[ChordMark]) -> String {
    if chords.is_empty() {
        return lyrics.to_string();
    }
    let slides = split_slides(lyrics);
    let mut out_slides = Vec::with_capacity(slides.len());
    for (slide_index, slide) in slides.iter().enumerate() {
        let mut out_lines = Vec::new();
        for (line_index, line) in slide.lines().enumerate() {
            let mut line_marks: Vec<&ChordMark> = chords
                .iter()
                .filter(|c| c.slide == slide_index as u32 && c.line == line_index as u32)
                .collect();
            if line_marks.is_empty() {
                out_lines.push(line.to_string());
                continue;
            }
            line_marks.sort_by_key(|c| c.column);
            let chars: Vec<char> = line.chars().collect();
            let mut out = String::new();
            let mut mark_idx = 0;
            for (col, ch) in chars.iter().enumerate() {
                while mark_idx < line_marks.len() && line_marks[mark_idx].column as usize <= col {
                    out.push('[');
                    out.push_str(&line_marks[mark_idx].chord);
                    out.push(']');
                    mark_idx += 1;
                }
                out.push(*ch);
            }
            while mark_idx < line_marks.len() {
                out.push('[');
                out.push_str(&line_marks[mark_idx].chord);
                out.push(']');
                mark_idx += 1;
            }
            out_lines.push(out);
        }
        out_slides.push(out_lines.join("\n"));
    }
    out_slides.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_standard_and_extended_chords_and_rejects_labels() {
        for chord in ["G", "Am", "C#m7", "Fmaj7", "Bbsus4", "D/F#", "G/B", "Asus2", "Eadd9", "Cdim7", "Gaug", "H", "Hm7", "N.C.", "Cm7b5"] {
            assert!(is_chord(chord), "expected chord: {chord}");
        }
        for not_chord in ["", "Chorus", "Verse 1", "2x", "All", "Softly", "Intro", "G major", "Hallelujah"] {
            assert!(!is_chord(not_chord), "expected non-chord: {not_chord}");
        }
    }

    #[test]
    fn parses_strips_and_round_trips_inline_chords() {
        let input = "Amazing [G]grace how [C]sweet the [G/B]sound\n[All] That saved a [D7]wretch like [G]me";
        let (clean, marks) = parse_inline_chords(input);
        assert_eq!(clean, "Amazing grace how sweet the sound\n[All] That saved a wretch like me");
        assert_eq!(strip_chords(input), clean);
        assert_eq!(marks.len(), 5);
        assert_eq!(marks[0], ChordMark { slide: 0, line: 0, column: 8, chord: "G".into() });
        assert_eq!(marks[3], ChordMark { slide: 0, line: 1, column: 19, chord: "D7".into() });
        assert_eq!(format_inline_chords(&clean, &marks), input);
    }
}
