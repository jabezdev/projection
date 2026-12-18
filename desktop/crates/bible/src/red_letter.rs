pub fn parse_ranges(raw: &str) -> Vec<(usize, usize)> {
    raw.split(',')
        .filter_map(|part| {
            let (a, b) = part.split_once(':')?;
            let start = a.parse::<usize>().ok()?;
            let end = b.parse::<usize>().ok()?;
            (start < end).then_some((start, end))
        })
        .collect()
}

pub fn format_ranges(ranges: &[(usize, usize)]) -> String {
    ranges.iter().map(|(a, b)| format!("{a}:{b}")).collect::<Vec<_>>().join(",")
}

pub fn merge_ranges(mut ranges: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    ranges.retain(|(a, b)| a < b);
    ranges.sort_unstable();
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (start, end) in ranges {
        if let Some(last) = out.last_mut() {
            if start <= last.1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        out.push((start, end));
    }
    out
}

const KJV_WHOLE_VERSE_RED: &[(u8, u16, u16, u16)] = &[
    (39, 5, 3, 48),
    (39, 6, 1, 34),
    (39, 7, 1, 27),
    (39, 10, 6, 42),
    (39, 11, 28, 30),
    (39, 13, 18, 23),
    (39, 13, 37, 50),
    (39, 18, 3, 20),
    (39, 18, 22, 35),
    (39, 20, 1, 16),
    (39, 23, 2, 39),
    (39, 24, 4, 51),
    (39, 25, 1, 46),
    (39, 28, 19, 20),
    (40, 4, 14, 32),
    (40, 13, 6, 37),
    (41, 6, 20, 49),
    (41, 10, 2, 16),
    (41, 11, 2, 13),
    (41, 12, 2, 12),
    (41, 12, 22, 40),
    (41, 12, 42, 59),
    (41, 15, 4, 32),
    (42, 3, 10, 21),
    (42, 5, 19, 47),
    (42, 6, 35, 40),
    (42, 6, 44, 51),
    (42, 6, 53, 58),
    (42, 10, 1, 18),
    (42, 10, 25, 30),
    (42, 14, 1, 4),
    (42, 14, 6, 7),
    (42, 14, 9, 21),
    (42, 14, 23, 31),
    (42, 15, 1, 27),
    (42, 16, 1, 16),
    (42, 16, 19, 28),
    (42, 16, 31, 33),
    (42, 17, 1, 26),
    (65, 1, 8, 8),
    (65, 1, 18, 20),
    (65, 2, 1, 29),
    (65, 3, 1, 22),
    (65, 22, 12, 16),
];

pub fn kjv_fallback_red_letter(bible_id: &str, book: u8, chapter: u16, verse: u16, text: &str) -> Vec<(usize, usize)> {
    if bible_id != "kjv" {
        return Vec::new();
    }
    let matches = KJV_WHOLE_VERSE_RED
        .iter()
        .any(|&(b, c, from, to)| b == book && c == chapter && verse >= from && verse <= to);
    if matches {
        let len = text.chars().count();
        if len > 0 {
            return vec![(0, len)];
        }
    }
    Vec::new()
}

pub fn clean_with_red_letter(segments: &[(String, bool)]) -> (String, Vec<(usize, usize)>) {
    let mut out = String::new();
    let mut ranges = Vec::new();
    let mut char_len = 0usize;
    let mut need_space = false;

    for (raw, is_red) in segments {
        let replaced = raw.replace('¶', " ");
        let mut iter = replaced.chars().peekable();
        let leading_ws = iter.peek().is_some_and(|c| c.is_whitespace());
        let trailing_ws = replaced.chars().last().is_some_and(|c| c.is_whitespace());
        let words: Vec<&str> = replaced.split_whitespace().collect();
        if words.is_empty() {
            if !out.is_empty() {
                need_space = true;
            }
            continue;
        }
        if !out.is_empty() && (need_space || leading_ws) {
            out.push(' ');
            char_len += 1;
        }
        let start = char_len;
        for (i, word) in words.iter().enumerate() {
            if i > 0 {
                out.push(' ');
                char_len += 1;
            }
            out.push_str(word);
            char_len += word.chars().count();
        }
        if *is_red && char_len > start {
            ranges.push((start, char_len));
        }
        need_space = trailing_ws;
    }

    (out, merge_ranges(ranges))
}
