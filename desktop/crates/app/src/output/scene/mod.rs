use protocol::{
    CaptureFit, LiveService, MediaFit, PlaybackState, ProgramState,
    SessionItem, SessionItemKind,
};
use render_engine::{Fit, VideoKey};

mod confidence;
#[cfg(test)]
mod element_tests;
mod elements;
mod feed;
mod media_plan;
mod projection;
mod style;

pub use confidence::*;
pub(crate) use elements::Context;
use elements::*;
pub use feed::*;
pub use media_plan::*;
pub use projection::*;
pub use style::*;

const VIDEO_EXTENSIONS: &[&str] = &["mp4", "m4v", "mov", "mkv", "webm", "avi"];
const NON_SONG_COLOR: &str = "#7d9baf";

fn is_video(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| VIDEO_EXTENSIONS.iter().any(|v| v.eq_ignore_ascii_case(e)))
}

fn active_item<'a>(program: &ProgramState, service: Option<&'a LiveService>) -> Option<&'a SessionItem> {
    service?.item(program.active_item_id.as_deref()?)
}

fn active_bible_look<'a>(program: &ProgramState, service: Option<&'a LiveService>) -> Option<&'a str> {
    let id = program.active_item_id.as_deref()?;
    service?.service.items.iter().find(|i| i.id == id).and_then(|i| match &i.content {
        protocol::model::ItemContent::Scripture { look, .. } => look.as_deref(),
        _ => None,
    })
}

fn foreground_video(item: Option<&SessionItem>, playback: Option<&PlaybackState>) -> Option<VideoKey> {
    let item = item?;
    let playback = playback?;
    match &item.kind {
        SessionItemKind::Video { path, .. } if playback.item_id == item.id && playback.path == *path => {
            Some(VideoKey::Session(playback.session_id))
        }
        _ => None,
    }
}

fn capture_on(item: Option<&SessionItem>, program: &ProgramState, confidence: bool) -> Option<(VideoKey, Fit)> {
    let (source, options) = item?.kind.capture_input(program.active_step_index)?;
    let (shown, fit) = if confidence { (options.confidence, options.confidence_fit) } else { (options.projection, options.projection_fit) };
    shown.then(|| (VideoKey::Capture(source.id.clone()), Fit::cover(fit == CaptureFit::Fill)))
}

fn media_fit(fit: Option<MediaFit>, fallback: Fit) -> Fit {
    match fit {
        Some(MediaFit::Fit) => Fit::Contain,
        Some(MediaFit::Fill) => Fit::Cover,
        Some(MediaFit::Stretch) => Fit::Stretch,
        None => fallback,
    }
}

fn item_fit(item: Option<&SessionItem>, fallback: Fit) -> Fit {
    match item.map(|i| &i.kind) {
        Some(SessionItemKind::Image { options, .. } | SessionItemKind::Video { options, .. }) => media_fit(options.fit, fallback),
        _ => fallback,
    }
}

#[cfg(test)]
mod stage_tests;
#[cfg(test)]
mod tests;
