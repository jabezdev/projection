use super::*;
use protocol::{CaptureInput, CaptureKind, CaptureOptions, CaptureSource};

fn tick(h: &mut Harness) -> Vec<EngineEvent> {
    let (engine, mut ports) = h.ports();
    engine.tick(&mut ports)
}

#[test]
fn an_image_with_a_hold_time_moves_to_the_next_item_when_it_runs_out() {
    let mut h = setup();
    h.items()[1].kind = SessionItemKind::Image { path: "bg.png".into(), options: VideoOptions { advance_ms: Some(10_000), ..Default::default() } };
    h.load();
    h.send(EngineCommand::GoToItem { item_id: "20".into() });
    assert_eq!(h.engine.snapshot().program_state.advance_at_ms, Some(11_000));
    h.now_ms = 10_999;
    assert!(tick(&mut h).is_empty());
    h.now_ms = 11_000;
    assert!(!tick(&mut h).is_empty());
    assert_eq!(selection(&h.engine), (Some(30), Some(0), "c"));
    assert_eq!(h.engine.snapshot().program_state.advance_at_ms, None);
}

#[test]
fn cueing_something_else_cancels_the_hold() {
    let mut h = setup();
    h.items()[1].kind = SessionItemKind::Image { path: "bg.png".into(), options: VideoOptions { advance_ms: Some(5_000), ..Default::default() } };
    h.load();
    h.send(EngineCommand::GoToItem { item_id: "20".into() });
    h.send(EngineCommand::GoToItem { item_id: "10".into() });
    h.now_ms = 60_000;
    assert!(tick(&mut h).is_empty());
    assert_eq!(selection(&h.engine).0, Some(10));
}

#[test]
fn a_capture_step_picks_its_input_and_next_leaves_the_item() {
    let mut h = setup();
    let source = |id: &str| CaptureSource { kind: CaptureKind::Window, id: id.into(), name: id.into() };
    let inputs = vec![CaptureInput { source: source("a"), options: CaptureOptions::default() }, CaptureInput { source: source("b"), options: CaptureOptions::default() }];
    h.items()[1].kind = SessionItemKind::Capture { source: source("a"), options: CaptureOptions::default(), inputs };
    h.load();
    h.send(EngineCommand::Cue { item_id: "20".into(), index: 1 });
    assert_eq!(selection(&h.engine), (Some(20), Some(1), ""));
    let program = h.engine.snapshot().program_state.clone();
    let item = h.engine.snapshot().service.as_ref().unwrap().item("20").unwrap().clone();
    assert_eq!(item.kind.capture_input(program.active_step_index).unwrap().0.id, "b");
    h.send(EngineCommand::Next);
    assert_eq!(selection(&h.engine).0, Some(30));
}

#[test]
fn a_slideshow_advances_through_its_slides_and_loops_when_enabled() {
    let mut h = setup();
    h.items()[1].kind = SessionItemKind::Presentation {
        path: "s1.png".into(),
        slides: vec!["s1.png".into(), "s2.png".into()],
        sections: vec![],
        advance_ms: Some(5_000),
        looping: true,
    };
    h.load();
    h.send(EngineCommand::GoToItem { item_id: "20".into() });
    assert_eq!(selection(&h.engine), (Some(20), Some(0), ""));
    assert_eq!(h.engine.snapshot().program_state.advance_at_ms, Some(6_000));
    h.now_ms = 6_000;
    assert!(!tick(&mut h).is_empty());
    assert_eq!(selection(&h.engine), (Some(20), Some(1), ""));
    assert_eq!(h.engine.snapshot().program_state.advance_at_ms, Some(11_000));
    h.now_ms = 11_000;
    assert!(!tick(&mut h).is_empty());
    assert_eq!(selection(&h.engine), (Some(20), Some(0), ""), "looping returns to the first slide");
}

#[test]
fn a_non_looping_slideshow_moves_to_the_next_item_after_its_last_slide() {
    let mut h = setup();
    h.items()[1].kind = SessionItemKind::Presentation {
        path: "s1.png".into(),
        slides: vec!["s1.png".into(), "s2.png".into()],
        sections: vec![],
        advance_ms: Some(4_000),
        looping: false,
    };
    h.load();
    h.send(EngineCommand::GoToItem { item_id: "20".into() });
    h.now_ms = 5_000;
    tick(&mut h);
    assert_eq!(selection(&h.engine), (Some(20), Some(1), ""));
    h.now_ms = 9_000;
    tick(&mut h);
    assert_eq!(selection(&h.engine), (Some(30), Some(0), "c"));
}
