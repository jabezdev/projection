fn is_root(c: char) -> bool {
    ('A'..='G').contains(&c)
}

fn accidental(c: char) -> bool {
    matches!(c, '#' | 'b' | '\u{266f}' | '\u{266d}')
}

fn quality_ok(mut rest: &str) -> bool {
    const WORDS: [&str; 8] = ["maj", "min", "dim", "aug", "sus", "add", "no", "M"];
    while !rest.is_empty() {
        if let Some(word) = WORDS.iter().find(|w| rest.starts_with(**w)) {
            rest = &rest[word.len()..];
            continue;
        }
        let c = rest.chars().next().unwrap_or(' ');
        if c.is_ascii_digit() || matches!(c, 'm' | '+' | '-' | '\u{b0}' | '\u{f8}' | '(' | ')' | ',') || accidental(c) {
            rest = &rest[c.len_utf8()..];
        } else {
            return false;
        }
    }
    true
}

pub fn is_chord(token: &str) -> bool {
    let token = token.trim_matches(|c| c == '(' || c == ')');
    let (main, bass) = token.split_once('/').map_or((token, None), |(m, b)| (m, Some(b)));
    let mut chars = main.chars();
    if !chars.next().is_some_and(is_root) {
        return false;
    }
    let rest = chars.as_str();
    let rest = rest.strip_prefix(accidental).unwrap_or(rest);
    if !quality_ok(rest) {
        return false;
    }
    bass.is_none_or(|b| {
        let mut chars = b.chars();
        chars.next().is_some_and(is_root) && chars.as_str().strip_prefix(accidental).unwrap_or(chars.as_str()).is_empty()
    })
}

fn is_neutral(token: &str) -> bool {
    let plain = token.trim_matches(|c: char| "()|:-/%.~\u{2013}".contains(c));
    plain.is_empty() || plain.eq_ignore_ascii_case("nc") || plain.eq_ignore_ascii_case("n.c") || (plain.len() <= 3 && plain.starts_with(['x', 'X']) && plain[1..].chars().all(|c| c.is_ascii_digit())) || plain.eq_ignore_ascii_case("repeat")
}

pub fn is_chord_line(line: &str) -> bool {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if tokens.is_empty() {
        return false;
    }
    let chords = tokens.iter().filter(|t| is_chord(t)).count();
    if chords == 0 || !tokens.iter().all(|t| is_chord(t) || is_neutral(t)) {
        return false;
    }
    chords >= 2 || tokens.iter().any(|t| is_chord(t) && t.trim_matches(|c| c == '(' || c == ')').chars().count() > 1)
}

pub fn is_tab_line(line: &str) -> bool {
    let trimmed = line.trim();
    let mut chars = trimmed.chars();
    let first = chars.next();
    let rest = chars.as_str();
    first.is_some_and(|c| "EADGBe".contains(c)) && rest.starts_with(['|', '-']) && rest.chars().filter(|c| matches!(c, '-' | '|')).count() >= 4
}

pub fn strip_inline(line: &str) -> (String, usize) {
    let mut out = String::new();
    let mut removed = 0;
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find(']').map(|c| c + open) else { break };
        let inner = &rest[open + 1..close];
        if is_chord(inner.trim()) || inner.trim().eq_ignore_ascii_case("nc") {
            out.push_str(&rest[..open]);
            removed += 1;
        } else {
            out.push_str(&rest[..=close]);
        }
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    (out, removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chord_names_are_recognised() {
        for chord in ["G", "Am", "F#m7", "D/F#", "Bb", "Cmaj7", "Gsus4", "Esus", "A7", "C#dim", "(G)", "Dadd9"] {
            assert!(is_chord(chord), "{chord}");
        }
        for word in ["Amen", "Be", "Dad", "Add", "Great", "Hello", "a"] {
            assert!(!is_chord(word), "{word}");
        }
    }

    #[test]
    fn chord_lines_are_told_from_lyrics() {
        assert!(is_chord_line("G       D/F#   Em   C"));
        assert!(is_chord_line("| Am  G |  x2"));
        assert!(is_chord_line("Am"));
        assert!(!is_chord_line("A"));
        assert!(!is_chord_line("A great God"));
        assert!(!is_chord_line("Amazing grace"));
        assert!(is_tab_line("e|-----0---1---|"));
    }

    #[test]
    fn inline_chords_are_removed_but_headings_stay() {
        assert_eq!(strip_inline("A[G]mazing [D/F#]grace [Chorus]"), ("Amazing grace [Chorus]".to_string(), 2));
    }
}
