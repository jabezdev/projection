use serde::{Deserialize, Serialize};

use crate::bible::{fold, Bible, Verse};
use crate::books::book;
use crate::store::Bibles;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SearchScope {
    #[default]
    All,
    OldTestament,
    NewTestament,
    Book { book: u8 },
    Chapter { book: u8, chapter: u16 },
}

impl SearchScope {
    pub fn contains(self, v: &Verse) -> bool {
        match self {
            Self::All => true,
            Self::OldTestament => v.book < 39,
            Self::NewTestament => v.book >= 39,
            Self::Book { book } => v.book == book,
            Self::Chapter { book, chapter } => v.book == book && v.chapter == chapter,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub reference: String,
    pub text: String,
    pub book: u8,
    pub chapter: u16,
    pub verse: u16,
    pub translation: String,
    pub abbreviation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct SearchResults {
    pub total: usize,
    pub hits: Vec<SearchHit>,
}

#[derive(Debug, Default)]
struct Branch {
    phrases: Vec<String>,
    words: Vec<String>,
}

#[derive(Debug, Default)]
struct Query {
    branches: Vec<Branch>,
    excluded_phrases: Vec<String>,
    excluded_words: Vec<String>,
    full_phrase: String,
}

fn parse_query(raw: &str) -> Query {
    let mut query = Query::default();
    let mut current = Branch::default();
    let chars: Vec<char> = raw.chars().collect();
    let mut i = 0;
    let mut positive_tokens = Vec::new();

    while i < chars.len() {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        if chars[i] == '|' {
            if !current.phrases.is_empty() || !current.words.is_empty() {
                query.branches.push(current);
                current = Branch::default();
            }
            i += 1;
            continue;
        }
        let negated = chars[i] == '-' && i + 1 < chars.len() && !chars[i + 1].is_whitespace();
        if negated {
            i += 1;
        }
        if i < chars.len() && (chars[i] == '"' || chars[i] == '“') {
            i += 1;
            let start = i;
            while i < chars.len() && chars[i] != '"' && chars[i] != '”' {
                i += 1;
            }
            let phrase: String = chars[start..i].iter().collect();
            if i < chars.len() {
                i += 1;
            }
            let cleaned = normalize_phrase(&phrase);
            if !cleaned.is_empty() {
                if negated {
                    query.excluded_phrases.push(cleaned);
                } else {
                    positive_tokens.push(cleaned.clone());
                    current.phrases.push(cleaned);
                }
            }
        } else {
            let start = i;
            while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '|' {
                i += 1;
            }
            let raw_word: String = chars[start..i].iter().collect();
            if !negated && raw_word == "OR" {
                if !current.phrases.is_empty() || !current.words.is_empty() {
                    query.branches.push(current);
                    current = Branch::default();
                }
                continue;
            }
            let folded = fold(&raw_word);
            for part in folded.split_whitespace() {
                if part.is_empty() {
                    continue;
                }
                if negated {
                    query.excluded_words.push(part.to_string());
                } else {
                    positive_tokens.push(part.to_string());
                    current.words.push(part.to_string());
                }
            }
        }
    }

    if !current.phrases.is_empty() || !current.words.is_empty() {
        query.branches.push(current);
    }
    query.full_phrase = positive_tokens.join(" ");
    query
}

fn normalize_phrase(text: &str) -> String {
    fold(text).split_whitespace().collect::<Vec<_>>().join(" ")
}

fn contains_word(text: &str, word: &str) -> bool {
    if word.chars().any(is_cjk) {
        return text.contains(word);
    }
    text.split(|c: char| !c.is_alphanumeric()).any(|t| t == word)
}

fn contains_prefix(text: &str, word: &str) -> bool {
    if word.chars().any(is_cjk) {
        return text.contains(word);
    }
    text.split(|c: char| !c.is_alphanumeric()).any(|t| t.starts_with(word))
}

fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x4E00..=0x9FFF | 0x3400..=0x4DBF | 0x3040..=0x30FF | 0xAC00..=0xD7AF)
}

fn score_branch(text: &str, branch: &Branch, full_phrase: &str, allow_relaxed: bool) -> Option<u8> {
    if !branch.phrases.iter().all(|p| text.contains(p.as_str())) {
        return None;
    }
    if branch.words.is_empty() {
        return Some(0);
    }
    if !full_phrase.is_empty() && branch.phrases.is_empty() && text.contains(full_phrase) {
        return Some(0);
    }
    let exact = branch.words.iter().filter(|w| contains_word(text, w)).count();
    if exact == branch.words.len() {
        return Some(1);
    }
    let prefix = branch.words.iter().filter(|w| contains_prefix(text, w)).count();
    if prefix == branch.words.len() {
        return Some(2);
    }
    if allow_relaxed && branch.phrases.is_empty() && branch.words.len() >= 3 && prefix >= branch.words.len() - 1 {
        return Some(3);
    }
    None
}

fn score_verse(text: &str, query: &Query) -> Option<u8> {
    if query.branches.is_empty() {
        return None;
    }
    if query.excluded_phrases.iter().any(|p| text.contains(p.as_str())) {
        return None;
    }
    if query.excluded_words.iter().any(|w| contains_prefix(text, w)) {
        return None;
    }
    let allow_relaxed = query.branches.len() == 1 && query.excluded_words.is_empty() && query.excluded_phrases.is_empty();
    query
        .branches
        .iter()
        .filter_map(|b| score_branch(text, b, &query.full_phrase, allow_relaxed))
        .min()
}

pub(crate) fn search_in_bible<'a>(bible: &'a Bible, query_text: &str, scope: SearchScope, limit: usize) -> (usize, Vec<(&'a Verse, u8)>) {
    let query = parse_query(query_text);
    if query.branches.is_empty() || limit == 0 {
        return (0, Vec::new());
    }
    let folded = bible.folded_texts();
    let mut tiers: [Vec<&'a Verse>; 4] = Default::default();
    let mut counts = [0usize; 4];

    for (v, text) in bible.verses().iter().zip(folded.iter()) {
        if !scope.contains(v) {
            continue;
        }
        let Some(tier) = score_verse(text, &query) else { continue };
        let idx = tier as usize;
        counts[idx] += 1;
        if tiers[idx].len() < limit {
            tiers[idx].push(v);
        }
    }

    let exact_total = counts[0] + counts[1] + counts[2];
    let total = if exact_total > 0 { exact_total } else { counts[3] };
    let mut out = Vec::new();
    for (tier, list) in tiers.into_iter().enumerate() {
        if tier == 3 && exact_total > 0 {
            break;
        }
        for v in list {
            out.push((v, tier as u8));
            if out.len() >= limit {
                return (total, out);
            }
        }
    }
    (total, out)
}

pub fn search_bibles(bibles: &Bibles, query: &str, translation: Option<&str>, scope: SearchScope, limit: usize) -> SearchResults {
    let targets: Vec<String> = match translation {
        Some(id) if !id.is_empty() && id != "all" => vec![id.to_string()],
        _ => bibles.list().into_iter().map(|b| b.id).collect(),
    };
    let mut total = 0usize;
    let mut scored: Vec<(u8, usize, SearchHit)> = Vec::new();
    for (order, id) in targets.iter().enumerate() {
        let Some(bible) = bibles.get(id) else { continue };
        let language = bible.info.language.clone();
        let abbr = bible.info.abbreviation.clone();
        let (count, matches) = search_in_bible(&bible, query, scope, limit);
        total += count;
        for (v, tier) in matches {
            let name = book(v.book).map(|b| b.name(&language).to_string()).unwrap_or_default();
            let place = if book(v.book).is_some_and(|b| b.single_chapter()) {
                format!("{name} {}", v.verse)
            } else {
                format!("{name} {}:{}", v.chapter, v.verse)
            };
            scored.push((
                tier,
                order,
                SearchHit {
                    reference: place,
                    text: v.text.clone(),
                    book: v.book,
                    chapter: v.chapter,
                    verse: v.verse,
                    translation: id.clone(),
                    abbreviation: abbr.clone(),
                },
            ));
        }
    }
    scored.sort_by_key(|(tier, order, hit)| (*tier, *order, hit.book, hit.chapter, hit.verse));
    scored.truncate(limit);
    SearchResults { total, hits: scored.into_iter().map(|(_, _, hit)| hit).collect() }
}
