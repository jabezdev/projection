use super::*;

#[test]
fn cueing_a_slide_stamps_when_it_started_so_builds_can_replay() {
    let mut h = setup();
    h.load();
    assert_eq!(h.engine.snapshot().program_state.slide_started_ms, 1_000);
    h.now_ms = 5_000;
    h.send(EngineCommand::NextStep);
    assert_eq!(h.engine.snapshot().program_state.slide_started_ms, 5_000);
    h.now_ms = 9_000;
    h.send(EngineCommand::SetStageMessage { text: "Hello".into() });
    assert_eq!(h.engine.snapshot().program_state.slide_started_ms, 5_000);
}

#[test]
fn saving_a_theme_with_a_layout_recompiles_its_motion() {
    use protocol::model::{Element, Layout, Theme};
    let mut h = setup();
    let layout = Layout { elements: vec![Element::field_box("a", "Name", (100, 100, 500, 100), "name", "Jane")], ..Layout::default() };
    h.send(EngineCommand::SaveTheme { theme: Theme { id: "t".into(), name: "T".into(), motion: None, layout: Some(layout) } });
    let saved = h.engine.snapshot().themes.iter().find(|t| t.id == "t").unwrap().clone();
    let motion = saved.motion.expect("compiled");
    assert_eq!(motion.fields[0].key, "name");
    assert_eq!(motion.layers.len(), 1);
}
