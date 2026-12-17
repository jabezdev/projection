use serde::{Deserialize, Serialize};

use crate::model::{Credits, EmphasisCue, Section, Service};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LiveService {
    pub service: Service,
    pub items: Vec<SessionItem>,
}

impl LiveService {
    pub fn id(&self) -> &str {
        &self.service.id
    }

    pub fn item(&self, id: &str) -> Option<&SessionItem> {
        self.items.iter().find(|item| item.id == id)
    }
}

fn is_false(v: &bool) -> bool {
    !*v
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct LiveSongAudio {
    pub path: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub autoplay: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub looping: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<u8>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub follow_lyrics: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StepTiming {
    pub step: u32,
    pub at_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct LiveSong {
    pub song_id: String,
    pub version_id: String,
    pub sections: Vec<Section>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub credits: Credits,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cues: Vec<LiveCue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<crate::model::SongLook>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music: Option<crate::model::SongMusic>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<LiveSongAudio>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub step_timings: Vec<StepTiming>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub step_backgrounds: Vec<Option<String>>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub has_title_slide: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub has_end_slide: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LiveCue {
    pub cue: EmphasisCue,
    #[serde(default)]
    pub steps: Vec<u32>,
}

impl LiveCue {
    pub fn place(cues: &[EmphasisCue], sections: &[(Option<String>, Section)]) -> Vec<LiveCue> {
        Self::place_offset(cues, sections, 0)
    }

    pub fn place_offset(cues: &[EmphasisCue], sections: &[(Option<String>, Section)], offset: u32) -> Vec<LiveCue> {
        let mut offsets = Vec::with_capacity(sections.len());
        let mut step = offset;
        for (_, section) in sections {
            let count = section.slides().len() as u32;
            offsets.push((step, count));
            step += count;
        }
        cues.iter()
            .map(|cue| {
                let slide = if cue.timing.unit == Some(crate::model::CueUnit::Section) { 0 } else { cue.slide };
                let steps = sections
                    .iter()
                    .zip(&offsets)
                    .filter(|((source, _), (_, count))| cue.section_id.is_some() && *source == cue.section_id && slide < *count)
                    .map(|(_, (start, _))| start + slide)
                    .enumerate()
                    .filter(|(n, _)| cue.timing.occurrence.is_none_or(|only| only as usize == *n))
                    .map(|(_, step)| step)
                    .collect();
                LiveCue { cue: cue.clone(), steps }
            })
            .collect()
    }
}

impl LiveService {
    pub fn cue(&self, item_id: &str, cue_id: &str) -> Option<&EmphasisCue> {
        self.item(item_id)?.song.as_ref()?.cues.iter().map(|c| &c.cue).find(|c| c.id == cue_id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionItem {
    pub id: String,
    pub title: Option<String>,
    pub kind: SessionItemKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub song: Option<LiveSong>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum SessionItemKind {
    Text {
        steps: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        parallel: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        captions: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        line_languages: Vec<Vec<String>>,
    },
    Image { path: String, #[serde(default)] options: VideoOptions },
    Video { path: String, #[serde(default)] options: VideoOptions },
    Audio { path: String, #[serde(default)] options: VideoOptions },
    Presentation {
        path: String,
        #[serde(default)]
        slides: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        sections: Vec<SlideSection>,
    },
    Capture {
        source: CaptureSource,
        #[serde(default)]
        options: CaptureOptions,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        inputs: Vec<CaptureInput>,
    },
    Section {},
}

impl SessionItemKind {
    pub fn text(steps: Vec<String>) -> Self {
        SessionItemKind::Text { steps, parallel: Vec::new(), captions: Vec::new(), line_languages: Vec::new() }
    }

    pub fn is_cueable(&self) -> bool {
        !matches!(self, SessionItemKind::Section {})
    }

    pub fn capture_input(&self, step: Option<u32>) -> Option<(&CaptureSource, &CaptureOptions)> {
        let SessionItemKind::Capture { source, options, inputs } = self else { return None };
        match step.and_then(|i| inputs.get(i as usize)).or(inputs.first()) {
            Some(input) => Some((&input.source, &input.options)),
            None => Some((source, options)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SlideSection {
    pub name: String,
    pub start: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CaptureInput {
    pub source: CaptureSource,
    #[serde(default)]
    pub options: CaptureOptions,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MediaFit {
    Fit,
    Fill,
    Stretch,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum CaptureKind {
    Screen,
    Window,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CaptureSource {
    pub kind: CaptureKind,
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum CaptureFit {
    #[default]
    Fit,
    Fill,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct CaptureOptions {
    pub projection: bool,
    pub confidence: bool,
    pub projection_fit: CaptureFit,
    pub confidence_fit: CaptureFit,
}

impl Default for CaptureOptions {
    fn default() -> Self {
        Self { projection: true, confidence: false, projection_fit: CaptureFit::Fit, confidence_fit: CaptureFit::Fit }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct VideoOptions {
    pub confidence: bool,
    pub looping: bool,
    pub start_ms: u64,
    pub end_ms: Option<u64>,
    pub volume: u8,
    pub rate_percent: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit: Option<MediaFit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advance_ms: Option<u64>,
}
impl Default for VideoOptions {
    fn default() -> Self { Self { confidence: false, looping: false, start_ms: 0, end_ms: None, volume: 100, rate_percent: 100, fit: None, advance_ms: None } }
}
