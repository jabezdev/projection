use serde::{Deserialize, Serialize};

use super::{Credits, Section, SectionKind};

pub(crate) fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct SongAudio {
    pub media_id: String,
    #[serde(skip_serializing_if = "is_false")]
    pub autoplay: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub looping: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<u8>,
    #[serde(skip_serializing_if = "is_false")]
    pub follow_lyrics: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct SongMusic {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capo: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bpm: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meter: Option<String>,
}

impl SongMusic {
    pub fn is_empty(&self) -> bool {
        self.capo.is_none() && self.bpm.is_none() && self.meter.is_none()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LyricTiming {
    pub entry: u32,
    pub slide: u32,
    pub at_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NamedArrangement {
    pub id: String,
    pub name: String,
    pub sections: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct TitleSlide {
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[serde(skip_serializing_if = "is_false")]
    pub show_credits: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum EndSlideKind {
    #[default]
    Blank,
    Marker,
    Title,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct EndSlide {
    pub enabled: bool,
    pub kind: EndSlideKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

pub fn expand_auto_chorus(sections: &[Section], arrangement: &[String]) -> Vec<String> {
    let Some(chorus) = sections.iter().find(|s| s.kind == SectionKind::Chorus) else {
        return arrangement.to_vec();
    };
    let mut out = Vec::with_capacity(arrangement.len() * 2);
    for (index, id) in arrangement.iter().enumerate() {
        out.push(id.clone());
        let is_verse = sections.iter().find(|s| &s.id == id).is_some_and(|s| s.kind == SectionKind::Verse);
        let next_is_chorus = arrangement.get(index + 1).is_some_and(|next| next == &chorus.id);
        if is_verse && !next_is_chorus {
            out.push(chorus.id.clone());
        }
    }
    out
}

pub fn credits_caption(credits: &Credits) -> String {
    let mut parts = Vec::new();
    if !credits.authors.is_empty() {
        let names: Vec<&str> = credits.authors.iter().map(|a| a.name.trim()).filter(|n| !n.is_empty()).collect();
        if !names.is_empty() {
            parts.push(names.join(", "));
        }
    }
    if let Some(copyright) = credits.copyright.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(copyright.to_string());
    }
    if let Some(ccli) = credits.ccli.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(format!("CCLI {ccli}"));
    }
    parts.join("\n")
}

pub fn parse_lrc_time(text: &str) -> Option<u64> {
    let raw = text.trim().trim_start_matches('[').trim_end_matches(']');
    let (mins, rest) = raw.split_once(':')?;
    let minutes: u64 = mins.trim().parse().ok()?;
    let (secs, frac) = match rest.split_once('.') {
        Some((s, f)) => (s.trim(), Some(f.trim())),
        None => (rest.trim(), None),
    };
    let seconds: u64 = secs.parse().ok()?;
    if seconds >= 60 {
        return None;
    }
    let millis = match frac {
        None | Some("") => 0,
        Some(f) if f.len() == 1 => f.parse::<u64>().ok()? * 100,
        Some(f) if f.len() == 2 => f.parse::<u64>().ok()? * 10,
        Some(f) => f[..3].parse::<u64>().ok()?,
    };
    Some(minutes * 60_000 + seconds * 1_000 + millis)
}

pub fn format_lrc_time(ms: u64) -> String {
    let minutes = ms / 60_000;
    let seconds = (ms % 60_000) / 1_000;
    let centis = (ms % 1_000) / 10;
    format!("{minutes:02}:{seconds:02}.{centis:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lrc_time_round_trips() {
        assert_eq!(parse_lrc_time("01:23.45"), Some(83_450));
        assert_eq!(parse_lrc_time("[00:05.5]"), Some(5_500));
        assert_eq!(parse_lrc_time("02:00"), Some(120_000));
        assert_eq!(parse_lrc_time("bad"), None);
        assert_eq!(format_lrc_time(83_450), "01:23.45");
    }

    #[test]
    fn auto_chorus_inserts_primary_chorus_after_verses_without_duplicating() {
        let sections = vec![
            Section { id: "v1".into(), kind: SectionKind::Verse, number: Some(1), lyrics: "one".into(), ..Default::default() },
            Section { id: "c1".into(), kind: SectionKind::Chorus, lyrics: "chorus".into(), ..Default::default() },
            Section { id: "v2".into(), kind: SectionKind::Verse, number: Some(2), lyrics: "two".into(), ..Default::default() },
            Section { id: "b1".into(), kind: SectionKind::Bridge, lyrics: "bridge".into(), ..Default::default() },
        ];
        assert_eq!(expand_auto_chorus(&sections, &["v1".into(), "v2".into(), "b1".into()]), ["v1", "c1", "v2", "c1", "b1"]);
        assert_eq!(expand_auto_chorus(&sections, &["v1".into(), "c1".into(), "v2".into()]), ["v1", "c1", "v2", "c1"]);
    }
}
