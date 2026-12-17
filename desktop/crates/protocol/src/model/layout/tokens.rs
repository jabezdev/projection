use super::Vars;

pub const TOKEN_NAMES: [&str; 28] = [
    "date", "time", "time.24", "time.seconds", "timer", "timer.label", "notes", "slide.image", "next.image", "weekday", "year", "service.title", "service.leader", "service.date", "item.title", "item.number", "item.count", "song.title",
    "song.authors", "song.copyright", "song.ccli", "slide", "slide.number", "slide.count", "next.slide", "next.item", "section", "message",
];

fn is_key(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
}

fn split(inner: &str) -> Option<(&str, Option<&str>)> {
    let (key, fallback) = match inner.split_once('|') {
        Some((key, fallback)) => (key, Some(fallback)),
        None => (inner, None),
    };
    is_key(key).then_some((key, fallback))
}

pub fn expand(text: &str, vars: &Vars) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        match split(&after[..close]) {
            Some((key, fallback)) => match vars.get(key).filter(|v| !v.is_empty()).map(String::as_str).or(fallback) {
                Some(value) => out.push_str(value),
                None if vars.contains_key(key) => {}
                None => out.push_str(&rest[open..open + close + 2]),
            },
            None => out.push_str(&rest[open..open + close + 2]),
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

pub fn tokens_in(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else { break };
        if let Some((key, _)) = split(&after[..close]) {
            if !found.iter().any(|k| k == key) {
                found.push(key.to_string());
            }
        }
        rest = &after[close + 1..];
    }
    found
}
