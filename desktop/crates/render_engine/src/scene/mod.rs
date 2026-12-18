mod confidence;
mod overlays;
mod style;
mod transform;
mod transition;

pub use confidence::{ConfidenceGroup, ConfidenceScene, ConfidenceStyle, StageClock, StageOverlay};
pub use overlays::{
    AnnouncementLayer, AnnouncementMode, AudienceMessageLayer, AudienceMessagePosition, AudienceMessageStyle,
    LogoStyle, OverlayAnchor, PropLayer, PropLayerKind,
};
pub use style::{LyricStyle, Shadow, Stroke, Vertical};
pub use transform::{OutputTransform, OverlayPattern, PostMask, PostMaskShape, PostWall};
pub(crate) use transition::{millis, Fade};
pub use transition::{Direction, Easing, Transition, TransitionKind};

use crate::frame::VideoKey;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Display {
    #[default]
    Live,
    Clear,
    Black,
    Logo,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MediaSource {
    Image(String),
    Video(VideoKey),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fit {
    #[default]
    Contain,
    Cover,
    Stretch,
}

impl Fit {
    pub fn cover(cover: bool) -> Self {
        if cover { Fit::Cover } else { Fit::Contain }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MediaLayer {
    pub source: MediaSource,
    pub fit: Fit,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MainScene {
    pub text: String,
    pub parallel: String,
    pub caption: String,
    pub display: Display,
    pub background: Option<MediaLayer>,
    pub logo: Option<MediaSource>,
    pub style: LyricStyle,
    pub transition_ms: f32,
    pub transition: Transition,
    pub motion: Option<MotionSceneInput>,
    pub layered: Vec<MotionSceneInput>,
    pub logo_style: LogoStyle,
    pub audience_message: Option<AudienceMessageLayer>,
    pub props: Vec<PropLayer>,
    pub announcement: Option<AnnouncementLayer>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PhaseEffect {
    pub kind: String,
    pub secs: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PhaseEffects {
    pub enter: Option<PhaseEffect>,
    pub hold: Option<PhaseEffect>,
    pub out: Option<PhaseEffect>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MotionSceneInput {
    pub template: motion::MotionTemplate,
    pub region: motion::Region,
    pub region_started_ms: i64,
    pub preview_time: Option<f32>,
    pub fields: std::collections::HashMap<String, String>,
    pub out_at_ms: Option<i64>,
    pub effects: PhaseEffects,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Scene {
    Main(MainScene),
    Confidence(ConfidenceScene),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Activity {
    pub redraw: bool,
    pub settled: bool,
    pub generation: u64,
    pub loading: bool,
}

impl Activity {
    pub fn and(self, other: Activity) -> Activity {
        Activity {
            redraw: self.redraw || other.redraw,
            settled: self.settled && other.settled,
            generation: self.generation + other.generation,
            loading: self.loading || other.loading,
        }
    }
}
