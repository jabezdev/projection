use protocol::model::Theme;
use protocol::{
    BackgroundFit, BackgroundKind, DisplayMode, LiveService, OutputConfig, OutputDef, OutputKind, OverlaysConfig,
    PlaybackState, ProgramState, SessionItemKind, MAIN_AUDIENCE,
};
use render_engine::{
    Display, MainScene, MediaLayer, MediaSource, MotionSceneInput, PhaseEffect, PhaseEffects, SlideText, VideoKey,
};

use crate::library::fit::{resolve_output_config, Fitter};

use super::*;

pub fn main_scene(config: &OutputConfig, program: &ProgramState, service: Option<&LiveService>, playback: Option<&PlaybackState>, themes: &[Theme]) -> MainScene {
    let default_output = OutputDef::new(MAIN_AUDIENCE, "Projection", OutputKind::Audience);
    output_main_scene(config, &default_output, (1920, 1080), None, program, service, playback, themes).0
}

#[allow(clippy::too_many_arguments)]
pub fn output_main_scene(
    config: &OutputConfig,
    output: &OutputDef,
    size: (u32, u32),
    fitter: Option<&Fitter>,
    program: &ProgramState,
    service: Option<&LiveService>,
    playback: Option<&PlaybackState>,
    themes: &[Theme],
) -> (MainScene, u32) {
    output_main_scene_with_overlays(config, &OverlaysConfig::default(), output, size, fitter, program, service, playback, themes)
}

#[allow(clippy::too_many_arguments)]
pub fn output_main_scene_with_overlays(
    config: &OutputConfig,
    overlays: &OverlaysConfig,
    output: &OutputDef,
    size: (u32, u32),
    fitter: Option<&Fitter>,
    program: &ProgramState,
    service: Option<&LiveService>,
    playback: Option<&PlaybackState>,
    themes: &[Theme],
) -> (MainScene, u32) {
    let item = active_item(program, service);
    let song_look = item.and_then(|i| i.song.as_ref()).and_then(|s| s.look.as_ref());
    let bible_look = active_bible_look(program, service);
    let looked = resolve_output_config(config, output, song_look, bible_look);
    let item_is_video = matches!(item.map(|i| &i.kind), Some(SessionItemKind::Video { .. }));
    let is_presentation = matches!(item.map(|i| &i.kind), Some(SessionItemKind::Presentation { .. }));
    let cleared = program.cleared;
    let background_cleared = if is_presentation { cleared.slide } else { cleared.background };
    let show_bg = output.shows_background() && !background_cleared;
    let fit = item_fit(item, Fit::cover(config.background_fit == BackgroundFit::Cover));
    let capture = capture_on(item, program, false).map(|(key, fit)| MediaLayer { source: MediaSource::Video(key), fit });
    let background = if show_bg {
        capture.or_else(|| program.background.as_ref().and_then(|bg| match bg.kind {
            BackgroundKind::Image => Some(MediaLayer { source: MediaSource::Image(bg.path.clone()), fit }),
            BackgroundKind::Video if item_is_video => {
                foreground_video(item, playback).map(|key| MediaLayer { source: MediaSource::Video(key), fit })
            }
            BackgroundKind::Video => Some(MediaLayer { source: MediaSource::Video(VideoKey::Ambient(bg.path.clone())), fit: Fit::Cover }),
            BackgroundKind::Shader => Some(MediaLayer { source: MediaSource::Video(shader_key(config, &bg.path)), fit: Fit::Cover }),
        }))
    } else {
        None
    };

    let words_cleared = match output.kind {
        OutputKind::LowerThird => cleared.slide || cleared.lower_third || !output.layers.lower_third,
        OutputKind::Audience => cleared.slide,
        OutputKind::Stage => true,
    };
    let show_words = output.shows_words() && !words_cleared;
    let (slide_text, sub_steps) = if !show_words {
        (SlideText::default(), 1)
    } else {
        let raw = SlideText {
            text: program.active_text.clone(),
            parallel: program.active_parallel.clone(),
            caption: program.active_caption.clone(),
        };
        if let Some(fitter) = fitter.filter(|_| !raw.text.trim().is_empty() && (output.id != MAIN_AUDIENCE || output.max_lines > 0)) {
            let pages = fitter.fit_for_output(output, size, song_look, bible_look, raw);
            let total = pages.len().max(1) as u32;
            let idx = (program.output_sub_step as usize).min(pages.len().saturating_sub(1));
            (pages.into_iter().nth(idx).unwrap_or_default(), total)
        } else {
            (raw, 1)
        }
    };

    let logo = Some(config.logo_path.trim()).filter(|p| !p.is_empty() && output.shows_background()).map(|path| {
        if is_video(path) {
            MediaSource::Video(VideoKey::Ambient(path.to_string()))
        } else {
            MediaSource::Image(path.to_string())
        }
    });
    let graphics_allowed = output.layers.graphics && !cleared.graphics && (output.kind != OutputKind::LowerThird || (output.layers.lower_third && !cleared.lower_third));
    let overlays_allowed = graphics_allowed && output.layers.overlays && !cleared.overlays;
    let motion = if graphics_allowed { motion_input(program, &program.motion, themes) } else { None };
    let layered = if overlays_allowed {
        program.layered.iter().filter_map(|state| motion_input(program, state, themes)).collect()
    } else {
        Vec::new()
    };

    let idle_logo = overlays.logo.show_when_idle
        && program.display == DisplayMode::Live
        && output.shows_background()
        && !is_black_preset(program)
        && program.active_item_id.is_none()
        && program.active_text.trim().is_empty()
        && background.is_none();
    let effective_display = if idle_logo {
        Display::Logo
    } else {
        match program.display {
            DisplayMode::Live => Display::Live,
            DisplayMode::Clear => Display::Clear,
            DisplayMode::Black => Display::Black,
            DisplayMode::Logo => Display::Logo,
        }
    };
    let announcement = build_announcement(overlays, output, program);
    let props = build_props(config, overlays, output, program, effective_display == Display::Logo);
    let audience_message = build_audience_message(output, program);

    let scene = MainScene {
        text: slide_text.text,
        parallel: slide_text.parallel,
        caption: slide_text.caption,
        display: effective_display,
        background,
        logo,
        style: lyric_style(&looked),
        transition_ms: looked.transition as f32,
        transition: transition(&looked),
        motion,
        layered,
        logo_style: build_logo_style(overlays),
        audience_message,
        props,
        announcement,
    };
    (scene, sub_steps)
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
