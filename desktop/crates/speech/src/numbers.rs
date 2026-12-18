const UNITS: [&str; 20] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen",
    "eighteen", "nineteen",
];
const TENS: [&str; 8] = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];

fn unit(word: &str) -> Option<u32> {
    match word {
        "oh" | "o" => None,
        _ => UNITS.iter().position(|u| *u == word).map(|n| n as u32),
    }
}

fn tens(word: &str) -> Option<u32> {
    TENS.iter().position(|t| *t == word).map(|n| (n as u32 + 2) * 10)
}

fn below_hundred(tokens: &[String], at: usize) -> Option<(u32, usize)> {
    let word = tokens.get(at)?;
    if let Some(t) = tens(word) {
        return match tokens.get(at + 1).and_then(|w| unit(w)).filter(|u| (1..=9).contains(u)) {
            Some(u) => Some((t + u, 2)),
            None => Some((t, 1)),
        };
    }
    unit(word).filter(|n| *n > 0).map(|n| (n, 1))
}

fn number_at(tokens: &[String], at: usize) -> Option<(u32, usize)> {
    let word = tokens.get(at)?;
    if let Ok(n) = word.parse::<u32>() {
        return Some((n, 1));
    }
    let (hundreds, used) = match (unit(word), tokens.get(at + 1).map(String::as_str)) {
        (Some(u), Some("hundred")) if (1..=9).contains(&u) => (u * 100, 2),
        _ if word == "hundred" => (100, 1),
        _ => return below_hundred(tokens, at),
    };
    let mut next = at + used;
    if tokens.get(next).is_some_and(|w| w == "and") {
        next += 1;
    }
    match below_hundred(tokens, next) {
        Some((rest, more)) => Some((hundreds + rest, next + more - at)),
        None => Some((hundreds, used)),
    }
}

pub fn normalize(text: &str) -> Vec<String> {
    let mut spaced = String::new();
    let chars: Vec<char> = text.to_lowercase().chars().collect();
    for (i, c) in chars.iter().enumerate() {
        let digit_before = i > 0 && chars[i - 1].is_ascii_digit();
        let digit_after = chars.get(i + 1).is_some_and(|n| n.is_ascii_digit());
        match c {
            ':' | '.' if digit_before && digit_after => spaced.push_str(" verse "),
            '-' | '–' | '—' if digit_before && digit_after => spaced.push_str(" to "),
            c if c.is_alphanumeric() => spaced.push(*c),
            '-' => spaced.push(' '),
            '\'' | '’' => {}
            _ => spaced.push(' '),
        }
    }
    let words: Vec<String> = spaced
        .split_whitespace()
        .map(|w| match w {
            "verses" | "versus" | "vs" => "verse".to_string(),
            "chapters" => "chapter".to_string(),
            "thru" | "through" | "until" => "to".to_string(),
            other => other.to_string(),
        })
        .collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < words.len() {
        match number_at(&words, at).filter(|_| words[at].parse::<u32>().is_err()) {
            Some((n, used)) => {
                out.push(n.to_string());
                at += used;
            }
            None => {
                out.push(words[at].clone());
                at += 1;
            }
        }
    }
    out
}

pub fn parse(text: &str) -> Option<u32> {
    let tokens = normalize(text);
    match tokens.as_slice() {
        [one] => one.parse().ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(text: &str) -> Vec<String> {
        normalize(text)
    }

    #[test]
    fn number_words_become_digits() {
        assert_eq!(n("John three sixteen"), ["john", "3", "16"]);
        assert_eq!(n("Psalm one hundred and nineteen"), ["psalm", "119"]);
        assert_eq!(n("Psalm twenty-three verse four"), ["psalm", "23", "verse", "4"]);
        assert_eq!(n("verse forty five"), ["verse", "45"]);
        assert_eq!(n("one hundred"), ["100"]);
        assert_eq!(n("two hundred twelve"), ["212"]);
    }

    #[test]
    fn colons_and_dashes_between_numbers_become_words() {
        assert_eq!(n("John 3:16-18"), ["john", "3", "verse", "16", "to", "18"]);
        assert_eq!(n("John 3.16"), ["john", "3", "verse", "16"]);
    }

    #[test]
    fn a_lone_number_parses() {
        assert_eq!(parse("twelve"), Some(12));
        assert_eq!(parse("12"), Some(12));
        assert_eq!(parse("twelve apples"), None);
    }
}
