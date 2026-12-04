use super::*;
use ::motion::{MotionTemplate, Region};
use protocol::model::{EmphasisCue, Theme};
use protocol::{Layer, LiveCue, LiveSong};

fn cue(id: &str, auto_out_ms: Option<u32>) -> LiveCue {
    let fields = [("line".to_string(), id.to_uppercase())].into();
    LiveCue { cue: EmphasisCue { id: id.into(), theme_id: "t".into(), fields, auto_out_ms, section_id: Some("v".into()), slide: 0 }, steps: vec![0] }
}

fn staged() -> Harness {
    let mut h = setup();
    h.items()[0].song = Some(LiveSong { song_id: "s".into(), version_id: "v1".into(), sections: Vec::new(), title: "Song".into(), credits: Default::default(), cues: vec![cue("holy", None), cue("amen", Some(2_000))] });
    h.load();
    let motion = MotionTemplate { id: "m".into(), name: "m".into(), duration_in: 0.5, duration_out: 0.5, ..MotionTemplate::default() };
    h.send(EngineCommand::SaveTheme { theme: Theme { id: "t".into(), name: "T".into(), motion: Some(motion) } });
    h
}

fn show(h: &mut Harness, cue_id: &str) {
    h.send(EngineCommand::ShowEmphasis { item_id: "10".into(), cue_id: cue_id.into() });
}

fn motion(h: &Harness) -> protocol::MotionState {
    h.engine.snapshot().program_state.motion.clone()
}

#[test]
fn pressing_a_cue_plays_it_in_and_pressing_again_takes_it_out() {
    let mut h = staged();
    show(&mut h, "holy");
    let state = motion(&h);
    assert_eq!((state.cue_id.as_deref(), state.region, state.fields["line"].as_str()), (Some("holy"), Region::In, "HOLY"));
    h.now_ms += 3_000;
    show(&mut h, "holy");
    assert_eq!((motion(&h).region, motion(&h).region_started_ms), (Region::Out, h.now_ms));
}

#[test]
fn a_different_cue_replaces_the_one_on_air() {
    let mut h = staged();
    show(&mut h, "holy");
    show(&mut h, "amen");
    assert_eq!((motion(&h).cue_id.as_deref(), motion(&h).region), (Some("amen"), Region::In));
}

#[test]
fn an_auto_out_cue_leaves_after_its_intro_and_hold_time() {
    let mut h = staged();
    show(&mut h, "amen");
    let state = motion(&h);
    assert_eq!(state.out_at_ms, Some(h.now_ms + 500 + 2_000));
    assert!(state.showing(h.now_ms + 2_400));
    assert!(!state.showing(h.now_ms + 2_500));
    h.now_ms += 3_000;
    show(&mut h, "amen");
    assert_eq!(motion(&h).region, Region::In);
}

#[test]
fn moving_through_the_lyrics_keeps_the_graphic_on_air() {
    let mut h = staged();
    show(&mut h, "holy");
    h.send(EngineCommand::Cue { item_id: "10".into(), index: 1 });
    assert_eq!((motion(&h).cue_id.as_deref(), motion(&h).region), (Some("holy"), Region::In));
}

#[test]
fn the_graphics_layer_clears_and_a_new_press_brings_it_back() {
    let mut h = staged();
    show(&mut h, "holy");
    h.send(EngineCommand::ClearAll);
    assert!(h.engine.snapshot().program_state.cleared.graphics);
    show(&mut h, "holy");
    let program = &h.engine.snapshot().program_state;
    assert!(!program.cleared.graphics);
    assert_eq!(program.motion.region, Region::In);
    h.send(EngineCommand::ClearLayer { layer: Layer::Graphics });
    assert!(h.engine.snapshot().program_state.cleared.graphics);
}

#[test]
fn unknown_cues_and_deleted_themes_do_nothing_harmful() {
    let mut h = staged();
    show(&mut h, "missing");
    assert_eq!(motion(&h).cue_id, None);
    show(&mut h, "holy");
    h.send(EngineCommand::DeleteTheme { theme_id: "t".into() });
    assert_eq!(motion(&h), protocol::MotionState::default());
}
