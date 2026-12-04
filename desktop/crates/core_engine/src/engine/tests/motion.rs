use super::*;
use ::motion::{MotionTemplate, Region};
use protocol::model::Theme;

fn themed(update: f32) -> Harness {
    let mut h = setup();
    h.items()[0].theme_id = Some("t".into());
    h.load();
    let motion = MotionTemplate { id: "m".into(), name: "m".into(), duration_in: 0.5, duration_out: 0.5, duration_update: update, ..MotionTemplate::default() };
    h.send(EngineCommand::SaveTheme { theme: Theme { id: "t".into(), name: "T".into(), motion: Some(motion) } });
    h.send(EngineCommand::Cue { item_id: "10".into(), index: 0 });
    h
}

fn region(h: &Harness) -> Region {
    h.engine.snapshot().program_state.motion.region
}

#[test]
fn a_theme_without_an_update_animation_replays_in_for_each_line() {
    let mut h = themed(0.0);
    assert_eq!(region(&h), Region::In);
    h.now_ms += 2_000;
    h.send(EngineCommand::Cue { item_id: "10".into(), index: 1 });
    assert_eq!(region(&h), Region::In);
    assert_eq!(h.engine.snapshot().program_state.motion.region_started_ms, h.now_ms);
}

#[test]
fn a_theme_with_an_update_animation_uses_it_for_new_lines() {
    let mut h = themed(0.4);
    h.send(EngineCommand::Cue { item_id: "10".into(), index: 1 });
    assert_eq!(region(&h), Region::Update);
}
