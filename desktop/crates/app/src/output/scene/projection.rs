use protocol::model::Theme;
use protocol::{
    BackgroundFit, BackgroundKind, DisplayMode, OutputConfig, PlaybackState, ProgramState, LiveService, SessionItemKind,
};
use render_engine::{
    Display, MainScene, MediaLayer, MediaSource, MotionSceneInput, PhaseEffect, PhaseEffects, VideoKey,
};

use super::*;

pub fn main_scene(config: &OutputConfig, program: &ProgramState, service: Option<&LiveService>, playback: Option<&PlaybackState>, themes: &[Theme]) -> MainScene {
    let item = active_item(program, service);
    let looked = match (active_bible_look(program, service), item.and_then(|i| i.song.as_ref())) {
        (Some(id), _) => config.with_bible_look(Some(id)),
        (None, Some(song)) => config.for_song(song.look.as_ref()),
        (None, None) => config.for_song(None),
    };
    let item_is_video = matches!(item.map(|i| &i.kind), Some(SessionItemKind::Video { .. }));
    let is_presentation = matches!(item.map(|i| &i.kind), Some(SessionItemKind::Presentation { .. }));
    let cleared = program.cleared;
    let background_cleared = if is_presentation { cleared.slide } else { cleared.background };
    let default_fit = match config.background_fit {
        BackgroundFit::Cover => Fit::Cover,
        BackgroundFit::Contain => Fit::Contain,
        BackgroundFit::BlurFill => Fit::BlurFill,
    };
    let fit = item_fit(item, default_fit);
    let shows_media = matches!(item.map(|i| &i.kind), Some(SessionItemKind::Image { .. } | SessionItemKind::Video { .. } | SessionItemKind::Presentation { .. }));
    let capture = capture_on(item, program, false).map(|(key, fit)| MediaLayer { source: MediaSource::Video(key), fit });
    let background = capture.or_else(|| program.background.as_ref().and_then(|bg| match bg.kind {
        BackgroundKind::Image => Some(MediaLayer { source: MediaSource::Image(image_source(config, &bg.path, shows_media)), fit }),
        BackgroundKind::Video if item_is_video => {
            foreground_video(item, playback).map(|key| MediaLayer { source: MediaSource::Video(key), fit })
        }
        BackgroundKind::Video => Some(MediaLayer { source: MediaSource::Video(VideoKey::Ambient(bg.path.clone())), fit: Fit::Cover }),
        BackgroundKind::Shader => Some(MediaLayer { source: MediaSource::Video(shader_key(config, &bg.path)), fit: Fit::Cover }),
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
        background_dim: background_dim(config, shows_media || capture_on(item, program, false).is_some()),
        background,
        logo,
        style: lyric_style(&looked),
        transition_ms: looked.transition as f32,
        transition: transition(&looked),
        motion: motion_input(program, &program.motion, themes),
        layered: program.layered.iter().filter_map(|state| motion_input(program, state, themes)).collect(),
    }
}

fn image_source(config: &OutputConfig, path: &str, shows_media: bool) -> String {
    let percent = config.background_blur.clamp(0.0, 100.0).round() as u8;
    if shows_media || percent == 0 { path.to_string() } else { render_engine::blurred_image(path, percent) }
}

fn background_dim(config: &OutputConfig, shows_media: bool) -> f32 {
    if shows_media { 0.0 } else { (config.background_dim.clamp(0.0, 80.0) / 100.0) as f32 }
}

pub fn style_sample_scene(config: &OutputConfig) -> MainScene {
    let program = ProgramState { active_text: "Your love never fails\nYour mercy remains".into(), ..ProgramState::default() };
    MainScene { logo: None, ..main_scene(config, &program, None, None, &[]) }
}

fn phase(effect: Option<&protocol::model::CueEffect>) -> Option<PhaseEffect> {
    effect.map(|e| PhaseEffect { kind: e.kind.clone(), secs: e.ms as f32 / 1000.0 })
}

fn effects(state: &protocol::MotionState) -> PhaseEffects {
    let Some(e) = state.effects.as_ref() else { return PhaseEffects::default() };
    PhaseEffects { enter: phase(e.enter.as_ref()), hold: phase(e.hold.as_ref()), out: phase(e.out.as_ref()) }
}

fn motion_input(program: &ProgramState, state: &protocol::MotionState, themes: &[Theme]) -> Option<MotionSceneInput> {
    if program.cleared.graphics || matches!(program.display, DisplayMode::Black | DisplayMode::Logo) {
        return None;
    }
    let id = state.theme_id.as_deref()?;
    let template = themes.iter().find(|t| t.id == id)?.motion.clone()?;
    let mut fields: std::collections::HashMap<String, String> = template.fields.iter().map(|f| (f.key.clone(), f.default.clone())).collect();
    fields.extend(state.fields.iter().map(|(k, v)| (k.clone(), v.clone())));
    Some(MotionSceneInput { template, region: state.region, region_started_ms: state.region_started_ms, preview_time: None, fields, out_at_ms: state.out_at_ms, effects: effects(state) })
}
