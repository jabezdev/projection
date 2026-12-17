use protocol::model::Theme;
use protocol::{
    BackgroundFit, BackgroundKind, DisplayMode, OutputConfig, PlaybackState, ProgramState, LiveService, SessionItemKind,
};
use render_engine::{Display, MainScene, MediaLayer, MediaSource, VideoKey};

use super::*;

pub fn main_scene(config: &OutputConfig, program: &ProgramState, service: Option<&LiveService>, playback: Option<&PlaybackState>, themes: &[Theme]) -> MainScene {
    let item = active_item(program, service);
    let ctx = Context { config, program, service, themes };
    let slide = item.filter(|_| !program.cleared.slide && program.display != DisplayMode::Black && program.display != DisplayMode::Logo).filter(|i| has_slide_layout(Some(i))).and_then(|i| slide_input(&ctx, i));
    let looked = match (active_bible_look(program, service), item.and_then(|i| i.song.as_ref())) {
        (Some(id), _) => config.with_bible_look(Some(id)),
        (None, Some(song)) => config.for_song(song.look.as_ref()),
        (None, None) => config.for_song(None),
    };
    let item_is_video = matches!(item.map(|i| &i.kind), Some(SessionItemKind::Video { .. }));
    let is_presentation = matches!(item.map(|i| &i.kind), Some(SessionItemKind::Presentation { .. }));
    let cleared = program.cleared;
    let background_cleared = if is_presentation { cleared.slide } else { cleared.background };
    let fit = item_fit(item, Fit::cover(config.background_fit == BackgroundFit::Cover));
    let capture = capture_on(item, program, false).map(|(key, fit)| MediaLayer { source: MediaSource::Video(key), fit });
    let background = capture.or_else(|| program.background.as_ref().and_then(|bg| match bg.kind {
        BackgroundKind::Image => Some(MediaLayer { source: MediaSource::Image(bg.path.clone()), fit }),
        BackgroundKind::Video if item_is_video => {
            foreground_video(item, playback).map(|key| MediaLayer { source: MediaSource::Video(key), fit })
        }
        BackgroundKind::Video => Some(MediaLayer { source: MediaSource::Video(VideoKey::Ambient(bg.path.clone())), fit: Fit::Cover }),
        BackgroundKind::Shader => Some(MediaLayer { source: MediaSource::Video(shader_key(config, &bg.path)), fit: Fit::Cover }),
    })).filter(|_| !background_cleared);
    let text = |value: &String| if cleared.slide || slide.is_some() { String::new() } else { value.clone() };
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
        style: lyric_style(&looked),
        transition_ms: looked.transition as f32,
        transition: transition(&looked),
        motion: graphic_input(&ctx, &program.motion),
        layered: slide.into_iter().chain(program.layered.iter().filter_map(|state| graphic_input(&ctx, state))).collect(),
    }
}

pub fn style_sample_scene(config: &OutputConfig) -> MainScene {
    let program = ProgramState { active_text: "Your love never fails\nYour mercy remains".into(), ..ProgramState::default() };
    MainScene { logo: None, ..main_scene(config, &program, None, None, &[]) }
}
