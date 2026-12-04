use protocol::model::Theme;
use protocol::{
    BackgroundFit, BackgroundKind, DisplayMode, OutputConfig, PlaybackState, ProgramState, LiveService, SessionItemKind,
};
use render_engine::{
    Display, MainScene, MediaLayer, MediaSource, MotionSceneInput, VideoKey,
};

use super::*;

pub fn main_scene(config: &OutputConfig, program: &ProgramState, service: Option<&LiveService>, playback: Option<&PlaybackState>, themes: &[Theme]) -> MainScene {
    let item = active_item(program, service);
    let item_is_video = matches!(item.map(|i| &i.kind), Some(SessionItemKind::Video { .. }));
    let is_presentation = matches!(item.map(|i| &i.kind), Some(SessionItemKind::Presentation { .. }));
    let cleared = program.cleared;
    let background_cleared = if is_presentation { cleared.slide } else { cleared.background };
    let fit_cover = config.background_fit == BackgroundFit::Cover;
    let capture = capture_on(item, false).map(|(key, cover)| MediaLayer { source: MediaSource::Video(key), cover });
    let background = capture.or_else(|| program.background.as_ref().and_then(|bg| match bg.kind {
        BackgroundKind::Image => Some(MediaLayer { source: MediaSource::Image(bg.path.clone()), cover: fit_cover }),
        BackgroundKind::Video if item_is_video => {
            foreground_video(item, playback).map(|key| MediaLayer { source: MediaSource::Video(key), cover: fit_cover })
        }
        BackgroundKind::Video => Some(MediaLayer { source: MediaSource::Video(VideoKey::Ambient(bg.path.clone())), cover: true }),
        BackgroundKind::Shader => Some(MediaLayer { source: MediaSource::Video(shader_key(config, &bg.path)), cover: true }),
    })).filter(|_| !background_cleared);
    let text = |value: &String| if cleared.slide { String::new() } else { value.clone() };
    let logo = Some(config.logo_path.trim()).filter(|p| !p.is_empty()).map(|path| {
        if is_video(path) {
            MediaSource::Video(VideoKey::Ambient(path.to_string()))
        } else {
            MediaSource::Image(path.to_string())
        }
    });
    MainScene {
        text: text(&program.active_text),
        parallel: text(&program.active_parallel),
        caption: text(&program.active_caption),
        display: match program.display {
            DisplayMode::Live => Display::Live,
            DisplayMode::Clear => Display::Clear,
            DisplayMode::Black => Display::Black,
            DisplayMode::Logo => Display::Logo,
        },
        background,
        logo,
        style: lyric_style(config),
        transition_ms: config.transition as f32,
        transition: transition(config),
        motion: motion_input(program, themes),
    }
}

pub fn style_sample_scene(config: &OutputConfig) -> MainScene {
    let program = ProgramState { active_text: "Your love never fails\nYour mercy remains".into(), ..ProgramState::default() };
    MainScene { logo: None, ..main_scene(config, &program, None, None, &[]) }
}

fn motion_input(program: &ProgramState, themes: &[Theme]) -> Option<MotionSceneInput> {
    if program.cleared.graphics || matches!(program.display, DisplayMode::Black | DisplayMode::Logo) {
        return None;
    }
    let state = &program.motion;
    let id = state.theme_id.as_deref()?;
    let template = themes.iter().find(|t| t.id == id)?.motion.clone()?;
    let mut fields: std::collections::HashMap<String, String> = template.fields.iter().map(|f| (f.key.clone(), f.default.clone())).collect();
    fields.extend(state.fields.iter().map(|(k, v)| (k.clone(), v.clone())));
    Some(MotionSceneInput { template, region: state.region, region_started_ms: state.region_started_ms, preview_time: None, fields, out_at_ms: state.out_at_ms })
}
