use protocol::{Background, BackgroundKind, LiveService, OutputConfig, ProgramState};
use render_engine::{MediaSource, ShaderSpec, TransitionKind, VideoKey};

use super::*;

fn shader_program() -> ProgramState {
    ProgramState { background: Some(Background { kind: BackgroundKind::Shader, path: "shader:aurora".into() }), ..Default::default() }
}

fn scene(config: &OutputConfig) -> render_engine::MainScene {
    main_scene(config, &shader_program(), None::<&LiveService>, None, &[])
}

#[test]
fn reduce_motion_turns_every_transition_into_a_cut() {
    let config = OutputConfig { reduce_motion: true, transition_kind: protocol::TransitionKind::Slide, transition: 600.0, confidence_transition: 400.0, ..Default::default() };
    let scene = scene(&config);
    assert_eq!((scene.transition.kind, scene.transition_ms), (TransitionKind::Cut, 0.0));
    assert_eq!(confidence_fade_ms(&config), 0.0);
}

#[test]
fn reduce_motion_freezes_animated_backgrounds() {
    let moving = scene(&OutputConfig::default());
    let still = scene(&OutputConfig { reduce_motion: true, ..Default::default() });
    let animate = |scene: render_engine::MainScene| {
        let MediaSource::Video(VideoKey::Shader(spec)) = scene.background.unwrap().source else { panic!("a shader background") };
        ShaderSpec::parse(&spec).unwrap().animate
    };
    assert!(animate(moving));
    assert!(!animate(still));
}

#[test]
fn without_reduce_motion_the_chosen_transition_stays() {
    let config = OutputConfig { transition_kind: protocol::TransitionKind::Slide, transition: 600.0, ..Default::default() };
    let scene = scene(&config);
    assert_eq!((scene.transition.kind, scene.transition_ms), (TransitionKind::Slide, 600.0));
    assert_eq!(confidence_fade_ms(&config), 250.0);
}

#[test]
fn text_bands_follow_the_look_settings() {
    use protocol::BandMode;
    use render_engine::BandMode as Mode;
    assert!(lyric_style(&OutputConfig::default()).band.is_none(), "bands start off");
    let config = OutputConfig { band_mode: BandMode::Widest, band_color: "#ff0000".into(), band_opacity: 50.0, band_padding: 40.0, ..Default::default() };
    let band = lyric_style(&config).band.unwrap();
    assert_eq!((band.mode, band.color, band.padding), (Mode::Widest, [1.0, 0.0, 0.0, 0.5], 40.0));
}

#[test]
fn text_animations_follow_the_look_and_stop_with_reduce_motion() {
    use render_engine::RevealKind;
    assert!(lyric_style(&OutputConfig::default()).text_in.is_none(), "text animations start off");
    let config = OutputConfig { text_in: protocol::TextIn::Cascade, text_in_ms: 900.0, ..Default::default() };
    let shown = lyric_style(&config).text_in.unwrap();
    assert_eq!((shown.kind, shown.ms), (RevealKind::Cascade, 900.0));
    assert!(lyric_style(&OutputConfig { reduce_motion: true, ..config }).text_in.is_none());
}

#[test]
fn the_gradient_fill_follows_its_toggle_and_colour() {
    assert!(lyric_style(&OutputConfig::default()).gradient.is_none());
    let config = OutputConfig { text_gradient: true, gradient_color: "#0000ff".into(), ..Default::default() };
    assert_eq!(lyric_style(&config).gradient, Some([0.0, 0.0, 1.0, 1.0]));
}
