use protocol::model::SectionKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    pub kind: SectionKind,
    pub number: Option<u32>,
    pub name: Option<String>,
    pub repeat: u32,
}

const VERSE: [&str; 13] = ["verse", "vers", "verso", "strophe", "stanza", "estrofa", "couplet", "kuplet", "\u{43a}\u{443}\u{43f}\u{43b}\u{435}\u{442}", "ayat", "bait", "strofa", "v"];
const CHORUS: [&str; 15] = ["chorus", "refrain", "koro", "coro", "estribillo", "refren", "refr\u{e3}o", "reff", "reffrein", "ref", "\u{43f}\u{440}\u{438}\u{43f}\u{435}\u{432}", "ritornello", "c", "r", "chor"];
const PRE: [&str; 5] = ["pre chorus", "prechorus", "pre", "pc", "pre coro"];
const BRIDGE: [&str; 6] = ["bridge", "puente", "jembatan", "ponte", "br", "b"];
const INTRO: [&str; 3] = ["intro", "introduction", "introducci\u{f3}n"];
const OUTRO: [&str; 4] = ["outro", "ending", "coda", "final"];
const TAG: [&str; 2] = ["tag", "turnaround"];
const OTHER: [&str; 4] = ["interlude", "instrumental", "solo", "break"];

fn kind_of(word: &str) -> Option<(SectionKind, bool)> {
    let single = word.chars().count() <= 2;
    let table: [(&[&str], SectionKind); 7] = [(&PRE, SectionKind::PreChorus), (&VERSE, SectionKind::Verse), (&CHORUS, SectionKind::Chorus), (&BRIDGE, SectionKind::Bridge), (&INTRO, SectionKind::Intro), (&OUTRO, SectionKind::Outro), (&TAG, SectionKind::Tag)];
    table.iter().find(|(words, _)| words.contains(&word)).map(|(_, kind)| (*kind, single))
}

fn split_digits(token: &str) -> (String, Option<u32>) {
    let letters: String = token.chars().take_while(|c| !c.is_ascii_digit()).collect();
    let digits = &token[letters.len()..];
    (letters, digits.parse().ok())
}

fn strip_repeat(text: &str) -> (String, u32) {
    let lower = text.trim().to_lowercase();
    let mut words: Vec<&str> = lower.split_whitespace().collect();
    let mut repeat = 1;
    if let Some(last) = words.last().copied() {
        let inner = last.trim_matches(['(', ')']);
        let times = inner.strip_prefix('x').or_else(|| inner.strip_suffix('x')).and_then(|n| n.parse::<u32>().ok());
        if let Some(n) = times {
            repeat = n.clamp(1, 4);
            words.pop();
        } else if (inner == "x" || inner == "times") && words.len() >= 2 {
            if let Ok(n) = words[words.len() - 2].trim_matches(['(', ')']).parse::<u32>() {
                repeat = n.clamp(1, 4);
                words.truncate(words.len() - 2);
            }
        }
    }
    (words.join(" "), repeat)
}

pub fn parse(line: &str, bracketed: bool) -> Option<Heading> {
    let trimmed = line.trim();
    let (inner, bracketed) = match trimmed.chars().next().zip(trimmed.chars().last()) {
        Some(('[', ']')) | Some(('(', ')')) | Some(('{', '}')) if trimmed.chars().count() > 2 => (&trimmed[1..trimmed.len() - 1], true),
        _ => (trimmed, bracketed),
    };
    let inner = inner.trim().trim_end_matches([':', '.']).trim();
    if inner.is_empty() || inner.chars().count() > 28 || inner.contains([',', '!', '?', ';']) {
        return None;
    }
    let (text, repeat) = strip_repeat(inner);
    let text = text.replace(['-', '_'], " ");
    let text = text.strip_prefix("repeat ").unwrap_or(&text).trim().to_string();
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let (words, number): (Vec<String>, Option<u32>) = match tokens.as_slice() {
        [a] => {
            let (letters, number) = split_digits(a);
            if letters.is_empty() { return None; }
            (vec![letters], number)
        }
        [a, b] if b.parse::<u32>().is_ok() => (vec![a.to_string()], b.parse().ok()),
        [a, b] if a.parse::<u32>().is_ok() => (vec![b.to_string()], a.parse().ok()),
        [a, b] => (vec![format!("{a} {b}")], None),
        [a, b, c] if c.parse::<u32>().is_ok() => (vec![format!("{a} {b}")], c.parse().ok()),
        _ => return None,
    };
    let word = words.first()?.as_str();
    if let Some((kind, single)) = kind_of(word) {
        if single && !bracketed && number.is_none() {
            return None;
        }
        return Some(Heading { kind, number, name: None, repeat });
    }
    if OTHER.contains(&word) {
        let label = format!("{}{}", capitalize(word), number.map(|n| format!(" {n}")).unwrap_or_default());
        return Some(Heading { kind: SectionKind::Other, number: None, name: Some(label), repeat });
    }
    None
}

pub fn label(heading: &Heading) -> String {
    let base = match heading.kind {
        SectionKind::Verse => "Verse",
        SectionKind::PreChorus => "Pre-chorus",
        SectionKind::Chorus => "Chorus",
        SectionKind::Bridge => "Bridge",
        SectionKind::Intro => "Intro",
        SectionKind::Outro => "Outro",
        SectionKind::Tag => "Tag",
        SectionKind::Other => return heading.name.clone().unwrap_or_else(|| "Part".into()),
    };
    match heading.number {
        Some(n) => format!("{base} {n}"),
        None => base.to_string(),
    }
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(line: &str) -> Option<(SectionKind, Option<u32>, u32)> {
        parse(line, false).map(|h| (h.kind, h.number, h.repeat))
    }

    #[test]
    fn common_headings_are_recognised() {
        assert_eq!(check("Verse 1"), Some((SectionKind::Verse, Some(1), 1)));
        assert_eq!(check("VERSE 2:"), Some((SectionKind::Verse, Some(2), 1)));
        assert_eq!(check("1 Verse"), Some((SectionKind::Verse, Some(1), 1)));
        assert_eq!(check("Chorus"), Some((SectionKind::Chorus, None, 1)));
        assert_eq!(check("Chorus x2"), Some((SectionKind::Chorus, None, 2)));
        assert_eq!(check("[Pre-Chorus]"), Some((SectionKind::PreChorus, None, 1)));
        assert_eq!(check("Bridge 2"), Some((SectionKind::Bridge, Some(2), 1)));
        assert_eq!(check("Koro"), Some((SectionKind::Chorus, None, 1)));
        assert_eq!(check("Estrofa 3"), Some((SectionKind::Verse, Some(3), 1)));
        assert_eq!(check("v2"), Some((SectionKind::Verse, Some(2), 1)));
        assert_eq!(check("Ending"), Some((SectionKind::Outro, None, 1)));
    }

    #[test]
    fn lyric_lines_are_not_headings() {
        assert_eq!(check("Amazing grace how sweet the sound"), None);
        assert_eq!(check("B"), None);
        assert_eq!(check("C"), None);
        assert_eq!(check("Chorus of angels sing, hallelujah"), None);
        assert!(parse("[C]", true).is_some());
    }

    #[test]
    fn other_parts_keep_their_name() {
        let heading = parse("Interlude", false).unwrap();
        assert_eq!((heading.kind, label(&heading)), (SectionKind::Other, "Interlude".to_string()));
    }

    #[test]
    fn labels_use_the_names_the_editor_reads() {
        let heading = parse("pre chorus 2", false).unwrap();
        assert_eq!(label(&heading), "Pre-chorus 2");
    }
}
