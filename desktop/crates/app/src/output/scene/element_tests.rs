use protocol::model::{Build, BuildKind, Element, Layout, Section, SectionKind, Service, Theme};
use protocol::{DisplayMode, LiveService, LiveSong, MotionState, OutputConfig, ProgramState, SessionItem, SessionItemKind};

use super::*;

fn project(items: Vec<SessionItem>) -> LiveService {
    LiveService { service: Service { id: "1".into(), scheduled_at_ms: 0, title: "Sunday".into(), leader: Some("Pastor Mark".into()), notes: None, ended_at_ms: None, items: Vec::new() }, items }
}

fn slide(layout: Option<Layout>) -> SessionItem {
    SessionItem { id: "s".into(), title: Some("Welcome".into()), kind: SessionItemKind::text(vec!["Hello".into(), "Again".into()]), song: None, background: None, layout }
}

fn welcome_layout() -> Layout {
    Layout {
        elements: vec![
            Element::field_box("t", "Title", (100, 100, 800, 200), "text", "x").built(Build::new(BuildKind::Fade, 0, 400)),
            Element::text("f", "Footer", (100, 800, 800, 100), "{service.title} with {service.leader}"),
        ],
        ..Layout::default()
    }
}

fn on_air(step: u32) -> ProgramState {
    ProgramState { active_item_id: Some("s".into()), active_step_index: Some(step), active_text: ["Hello", "Again"][step as usize].into(), slide_started_ms: 4_000, ..ProgramState::default() }
}

#[test]
fn a_slide_with_a_layout_replaces_the_lyric_text_and_replays_its_builds() {
    let live = project(vec![slide(Some(welcome_layout()))]);
    let scene = main_scene(&OutputConfig::default(), &on_air(0), Some(&live), None, &[]);
    assert!(scene.text.is_empty());
    let input = &scene.layered[0];
    assert_eq!((input.region, input.region_started_ms), (motion::Region::In, 4_000));
    assert_eq!(input.fields["text"], "Hello");
    assert_eq!(input.fields["e.f"], "Sunday with Pastor Mark");
}

#[test]
fn a_slide_without_a_layout_still_shows_plain_text() {
    let live = project(vec![slide(None)]);
    let scene = main_scene(&OutputConfig::default(), &on_air(0), Some(&live), None, &[]);
    assert_eq!(scene.text, "Hello");
    assert!(scene.layered.is_empty());
}

#[test]
fn clearing_the_slide_or_going_black_hides_the_layout() {
    let live = project(vec![slide(Some(welcome_layout()))]);
    let config = OutputConfig::default();
    let cleared = ProgramState { cleared: protocol::Cleared { slide: true, ..Default::default() }, ..on_air(0) };
    assert!(main_scene(&config, &cleared, Some(&live), None, &[]).layered.is_empty());
    for display in [DisplayMode::Black, DisplayMode::Logo, DisplayMode::Clear] {
        let program = ProgramState { display, ..on_air(0) };
        assert!(main_scene(&config, &program, Some(&live), None, &[]).layered.is_empty(), "{display:?}");
    }
}

#[test]
fn one_slide_can_override_the_style_of_the_whole_layout() {
    let mut layout = welcome_layout();
    layout.slide_styles.insert("1".into(), [("size".to_string(), "9".to_string())].into_iter().collect());
    let live = project(vec![slide(Some(layout))]);
    let size = |step| {
        let scene = main_scene(&OutputConfig::default(), &on_air(step), Some(&live), None, &[]);
        match &scene.layered[0].template.layers.iter().find(|l| l.id == "t.text").unwrap().kind {
            motion::LayerKind::Text { size, .. } => *size,
            _ => 0.0,
        }
    };
    assert_eq!(size(0), 6.0 * 19.2);
    assert_eq!(size(1), 9.0 * 19.2);
}

#[test]
fn graphic_fields_expand_tokens_from_the_song_on_air() {
    let verse = Section { id: "v".into(), kind: SectionKind::Verse, number: Some(1), name: None, color: None, lyrics: "one".into() };
    let song = LiveSong { song_id: "s".into(), version_id: "v1".into(), sections: vec![verse], title: "Amazing Grace".into(), credits: Default::default(), cues: Vec::new(), look: None };
    let item = SessionItem { id: "s".into(), title: Some("Amazing Grace".into()), kind: SessionItemKind::text(vec!["one".into()]), song: Some(song), background: None, layout: None };
    let live = project(vec![item]);
    let layout = Layout { elements: vec![Element::field_box("n", "Line", (0, 0, 500, 100), "line", "x")], ..Layout::default() };
    let themes = [Theme::from_layout("t", "T", layout)];
    let motion = MotionState { theme_id: Some("t".into()), fields: [("line".to_string(), "Now singing: {song.title|a song}".to_string())].into_iter().collect(), ..Default::default() };
    let program = ProgramState { motion, active_item_id: Some("s".into()), ..ProgramState::default() };
    let scene = main_scene(&OutputConfig::default(), &program, Some(&live), None, &themes);
    assert_eq!(scene.motion.unwrap().fields["line"], "Now singing: Amazing Grace");
}

#[test]
fn a_layout_theme_follows_the_operators_font_and_size() {
    let layout = Layout { elements: vec![Element::field_box("n", "Line", (0, 0, 500, 100), "line", "x")], ..Layout::default() };
    let themes = [Theme::from_layout("t", "T", layout)];
    let program = ProgramState { motion: MotionState { theme_id: Some("t".into()), ..Default::default() }, ..ProgramState::default() };
    let config = OutputConfig { font: "Georgia".into(), ..OutputConfig::default() };
    let template = main_scene(&config, &program, None, None, &themes).motion.unwrap().template;
    assert!(matches!(&template.layers[0].kind, motion::LayerKind::Text { font, .. } if font == "Georgia"));
}

fn stage_theme() -> Theme {
    let layout = Layout {
        kind: protocol::model::LayoutKind::Stage,
        elements: vec![Element::text("now", "Now", (30, 100, 940, 500), "{slide}"), Element::text("next", "Next", (30, 700, 940, 200), "Next: {next.slide|nothing}")],
        ..Layout::default()
    };
    Theme::from_layout("stage1", "Stage", layout)
}

#[test]
fn a_chosen_stage_layout_shows_the_current_and_next_slide() {
    let live = project(vec![slide(None)]);
    let config = OutputConfig { stage_layout: "stage1".into(), ..OutputConfig::default() };
    let themes = [stage_theme()];
    let (first, last) = (on_air(0), on_air(1));
    let input = stage_input(&Context { config: &config, program: &first, service: Some(&live), themes: &themes }).expect("a stage layout");
    assert_eq!((input.fields["e.now"].as_str(), input.fields["e.next"].as_str()), ("Hello", "Next: Again"));
    let input = stage_input(&Context { config: &config, program: &last, service: Some(&live), themes: &themes }).expect("a stage layout");
    assert_eq!((input.fields["e.now"].as_str(), input.fields["e.next"].as_str()), ("Again", "Next: nothing"));
}

#[test]
fn no_stage_layout_is_used_unless_one_is_chosen_and_is_a_stage_layout() {
    let config = OutputConfig::default();
    let themes = [stage_theme()];
    let program = ProgramState::default();
    assert!(stage_input(&Context { config: &config, program: &program, service: None, themes: &themes }).is_none());
    let lower = Theme::from_layout("lt", "LT", Layout::default());
    let config = OutputConfig { stage_layout: "lt".into(), ..OutputConfig::default() };
    assert!(stage_input(&Context { config: &config, program: &program, service: None, themes: &[lower] }).is_none());
}
