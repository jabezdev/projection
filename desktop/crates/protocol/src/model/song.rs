use serde::{Deserialize, Serialize};

use super::song_extras::is_false;
use super::{
    expand_auto_chorus, ChordMark, Credits, EmphasisCue, EndSlide, LyricTiming, NamedArrangement,
    SongAudio, SongLook, SongMusic, TitleSlide,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub credits: Credits,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music: Option<SongMusic>,
    pub current: SongVersion,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct SongVersion {
    pub id: String,
    pub number: u32,
    pub sections: Vec<Section>,
    pub arrangement: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cues: Vec<EmphasisCue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<SongLook>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<SongAudio>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub timings: Vec<LyricTiming>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arrangements: Vec<NamedArrangement>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub auto_chorus: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_slide: Option<TitleSlide>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_slide: Option<EndSlide>,
}

impl SongVersion {
    pub fn same_content(&self, other: &SongVersion) -> bool {
        self.sections == other.sections
            && self.arrangement == other.arrangement
            && self.background == other.background
            && self.cues == other.cues
            && self.look == other.look
            && self.audio == other.audio
            && self.timings == other.timings
            && self.arrangements == other.arrangements
            && self.auto_chorus == other.auto_chorus
            && self.title_slide == other.title_slide
            && self.end_slide == other.end_slide
    }

    pub fn section(&self, id: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.id == id)
    }

    pub fn effective_arrangement(&self, arrangement_id: Option<&str>) -> Vec<String> {
        let base = arrangement_id
            .and_then(|id| self.arrangements.iter().find(|a| a.id == id))
            .map(|a| a.sections.as_slice())
            .unwrap_or(&self.arrangement);
        if self.auto_chorus {
            expand_auto_chorus(&self.sections, base)
        } else {
            base.to_vec()
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SectionKind {
    Verse,
    PreChorus,
    Chorus,
    Bridge,
    Intro,
    Outro,
    Tag,
    #[default]
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    pub id: String,
    pub kind: SectionKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    pub lyrics: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chords: Vec<ChordMark>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub line_languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub slide_notes: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct SectionPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<SectionKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lyrics: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chords: Option<Vec<ChordMark>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_languages: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slide_notes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
}

impl SectionPatch {
    pub fn is_empty(&self) -> bool {
        *self == SectionPatch::default()
    }

    pub fn apply(&self, id: &str, base: Option<&Section>) -> Section {
        Section {
            id: id.to_string(),
            kind: self.kind.or(base.map(|b| b.kind)).unwrap_or(SectionKind::Other),
            number: self.number.or(base.and_then(|b| b.number)),
            name: self.name.clone().or(base.and_then(|b| b.name.clone())),
            color: self.color.clone().or(base.and_then(|b| b.color.clone())),
            lyrics: self.lyrics.clone().or(base.map(|b| b.lyrics.clone())).unwrap_or_default(),
            chords: self.chords.clone().or(base.map(|b| b.chords.clone())).unwrap_or_default(),
            line_languages: self.line_languages.clone().or(base.map(|b| b.line_languages.clone())).unwrap_or_default(),
            notes: self.notes.clone().or(base.and_then(|b| b.notes.clone())),
            slide_notes: self.slide_notes.clone().or(base.map(|b| b.slide_notes.clone())).unwrap_or_default(),
            background: self.background.clone().or(base.and_then(|b| b.background.clone())),
        }
    }
}
