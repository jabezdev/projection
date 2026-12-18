use serde::{Deserialize, Serialize};

use super::OverlayTargets;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum AnnouncementDisplayMode {
    #[default]
    Fullscreen,
    Banner,
    CornerCard,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AnnouncementControl {
    Pause,
    Resume,
    Stop,
    Next,
    Prev,
    Jump { index: usize },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct AnnouncementSlide {
    pub id: String,
    pub title: String,
    pub body: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<u32>,
    pub enabled: bool,
}

impl Default for AnnouncementSlide {
    fn default() -> Self {
        Self {
            id: String::new(),
            title: String::new(),
            body: String::new(),
            image_path: None,
            duration_secs: None,
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct AnnouncementLoop {
    pub id: String,
    pub name: String,
    pub interval_secs: u32,
    pub shuffle: bool,
    pub display_mode: AnnouncementDisplayMode,
    pub stop_on_cue: bool,
    pub targets: OverlayTargets,
    pub slides: Vec<AnnouncementSlide>,
}

impl Default for AnnouncementLoop {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            interval_secs: 8,
            shuffle: false,
            display_mode: AnnouncementDisplayMode::Fullscreen,
            stop_on_cue: true,
            targets: OverlayTargets::AudienceOnly,
            slides: Vec::new(),
        }
    }
}

impl AnnouncementLoop {
    pub fn enabled_slides(&self) -> Vec<&AnnouncementSlide> {
        self.slides.iter().filter(|slide| slide.enabled).collect()
    }

    pub fn slide_durations_ms(&self) -> Vec<u64> {
        let fallback = self.interval_secs.max(2) as u64 * 1000;
        self.enabled_slides()
            .into_iter()
            .map(|slide| slide.duration_secs.filter(|s| *s >= 2).map_or(fallback, |s| s as u64 * 1000))
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActiveAnnouncement {
    pub loop_id: String,
    pub slide_index: usize,
    pub slide_count: usize,
    pub playing: bool,
    pub interval_ms: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub slide_durations_ms: Vec<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_advance_at_ms: Option<i64>,
    #[serde(default)]
    pub shuffle: bool,
    #[serde(default)]
    pub stop_on_cue: bool,
    #[serde(default)]
    pub targets: OverlayTargets,
}

impl ActiveAnnouncement {
    pub fn current_duration_ms(&self) -> u64 {
        self.slide_durations_ms
            .get(self.slide_index)
            .copied()
            .filter(|ms| *ms >= 1000)
            .unwrap_or_else(|| self.interval_ms.max(1000))
    }
}

pub fn default_announcements() -> Vec<AnnouncementLoop> {
    vec![AnnouncementLoop {
        id: "loop-preservice".into(),
        name: "Pre-service announcements".into(),
        interval_secs: 8,
        shuffle: false,
        display_mode: AnnouncementDisplayMode::Fullscreen,
        stop_on_cue: true,
        targets: OverlayTargets::AudienceOnly,
        slides: vec![
            AnnouncementSlide {
                id: "ann-1".into(),
                title: "Welcome to Sunday Service".into(),
                body: "We are glad you are here today. Service begins shortly.".into(),
                image_path: None,
                duration_secs: None,
                enabled: true,
            },
            AnnouncementSlide {
                id: "ann-2".into(),
                title: "Midweek Prayer & Bible Study".into(),
                body: "Wednesdays at 7:00 PM in the Fellowship Hall. Everyone is welcome.".into(),
                image_path: None,
                duration_secs: None,
                enabled: true,
            },
            AnnouncementSlide {
                id: "ann-3".into(),
                title: "Coffee & Fellowship".into(),
                body: "Stay after the service for coffee and refreshments in the foyer.".into(),
                image_path: None,
                duration_secs: None,
                enabled: true,
            },
        ],
    }]
}
