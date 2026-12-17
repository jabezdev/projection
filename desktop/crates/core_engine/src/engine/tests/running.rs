use super::*;
use protocol::model::{ItemContent, ItemTiming, ServiceItem};
use protocol::ScheduledStart;

fn model(id: i64, timing: Option<ItemTiming>) -> ServiceItem {
    ServiceItem { id: id.to_string(), title: None, notes: None, background: None, timing, content: ItemContent::Text { steps: Vec::new() } }
}

fn header(id: i64, timing: Option<ItemTiming>) -> ServiceItem {
    ServiceItem { content: ItemContent::Header, ..model(id, timing) }
}

fn every(seconds: u32, repeat: bool) -> Option<ItemTiming> {
    Some(ItemTiming { advance_s: Some(seconds), repeat, ..Default::default() })
}

fn plan(h: &mut Harness, items: Vec<ServiceItem>) {
    h.store.services.borrow_mut()[0].service.items = items;
}

fn tick(h: &mut Harness) -> Vec<EngineEvent> {
    let (engine, mut ports) = h.ports();
    engine.tick(&mut ports)
}

fn at(h: &mut Harness, seconds: i64) {
    h.now_ms = 1_000 + seconds * 1_000;
    tick(h);
}

#[test]
fn timed_slides_step_through_an_item_and_then_move_on() {
    let mut h = setup();
    plan(&mut h, vec![model(10, every(5, false)), model(20, None), model(30, None)]);
    h.load();
    assert_eq!(h.engine.snapshot().program_state.advance_at_ms, Some(6_000));
    at(&mut h, 5);
    assert_eq!(selection(&h.engine), (Some(10), Some(1), "b"));
    at(&mut h, 10);
    assert_eq!(selection(&h.engine).0, Some(20));
    assert_eq!(h.engine.snapshot().program_state.advance_at_ms, None);
}

#[test]
fn an_item_set_to_repeat_starts_over_instead_of_leaving() {
    let mut h = setup();
    plan(&mut h, vec![model(10, every(4, true)), model(20, None), model(30, None)]);
    h.load();
    at(&mut h, 4);
    at(&mut h, 8);
    assert_eq!(selection(&h.engine), (Some(10), Some(0), "a"));
    assert_eq!(h.engine.snapshot().program_state.advance_at_ms, Some(13_000));
}

#[test]
fn a_section_that_repeats_loops_its_items_and_never_runs_into_the_next_section() {
    let mut h = setup();
    h.items().insert(0, section(1));
    h.items().insert(3, section(4));
    plan(&mut h, vec![header(1, every(3, true)), model(10, None), model(20, None), header(4, None), model(30, None)]);
    h.load();
    assert_eq!(selection(&h.engine), (Some(10), Some(0), "a"));
    at(&mut h, 3);
    at(&mut h, 6);
    assert_eq!(selection(&h.engine).0, Some(20));
    at(&mut h, 9);
    assert_eq!(selection(&h.engine), (Some(10), Some(0), "a"));
}

#[test]
fn a_video_moves_on_the_set_time_after_it_ends() {
    let mut h = setup();
    h.items()[1].kind = SessionItemKind::Video { path: "a.mp4".into(), options: VideoOptions::default() };
    plan(&mut h, vec![model(10, None), model(20, every(2, false)), model(30, None)]);
    h.load();
    h.send(EngineCommand::GoToItem { item_id: "20".into() });
    assert_eq!(h.engine.snapshot().program_state.advance_at_ms, None);
    let playback = h.playback().clone();
    h.now_ms = 11_000;
    h.report(PlaybackReport { session_id: playback.session_id, generation: playback.generation, phase: PlaybackPhase::Ended, position_ms: 9_000, duration_ms: Some(9_000), error: None });
    assert_eq!(h.engine.snapshot().program_state.advance_at_ms, Some(13_000));
    h.now_ms = 13_000;
    tick(&mut h);
    assert_eq!(selection(&h.engine).0, Some(30));
}

#[test]
fn holding_the_timers_stops_them_and_letting_go_starts_the_wait_again() {
    let mut h = setup();
    plan(&mut h, vec![model(10, every(5, false)), model(20, None), model(30, None)]);
    h.load();
    h.send(EngineCommand::SetTimersHeld { held: true });
    assert_eq!(h.engine.snapshot().program_state.advance_at_ms, None);
    at(&mut h, 60);
    assert_eq!(selection(&h.engine).1, Some(0));
    h.now_ms = 61_000;
    h.send(EngineCommand::SetTimersHeld { held: false });
    assert_eq!(h.engine.snapshot().program_state.advance_at_ms, Some(66_000));
}

#[test]
fn a_scheduled_start_cues_its_item_once_and_a_missed_one_is_dropped() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::SetStarts { starts: vec![ScheduledStart { item_id: "30".into(), at_ms: 20_000 }, ScheduledStart { item_id: "20".into(), at_ms: 5_000 }] });
    assert_eq!(h.engine.snapshot().program_state.starts[0].item_id, "20");
    h.now_ms = 4_999;
    assert!(tick(&mut h).is_empty());
    h.now_ms = 5_000;
    tick(&mut h);
    assert_eq!(selection(&h.engine).0, Some(20));
    assert_eq!(h.engine.snapshot().program_state.starts.len(), 1);
    h.now_ms = 100_000;
    tick(&mut h);
    assert_eq!(selection(&h.engine).0, Some(20));
    assert!(h.engine.snapshot().program_state.starts.is_empty());
}

#[test]
fn held_timers_do_not_fire_a_scheduled_start() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::SetTimersHeld { held: true });
    h.send(EngineCommand::SetStarts { starts: vec![ScheduledStart { item_id: "30".into(), at_ms: 2_000 }] });
    h.now_ms = 3_000;
    assert!(tick(&mut h).is_empty());
    assert_eq!(selection(&h.engine).0, Some(10));
}

#[test]
fn shown_items_are_remembered_until_reset_or_a_new_service() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::Next);
    h.send(EngineCommand::Next);
    h.send(EngineCommand::GoToItem { item_id: "10".into() });
    assert_eq!(h.engine.snapshot().program_state.shown_item_ids, ["10", "20"]);
    h.send(EngineCommand::ResetProgress);
    assert!(h.engine.snapshot().program_state.shown_item_ids.is_empty());
    h.send(EngineCommand::GoToItem { item_id: "30".into() });
    h.load();
    assert_eq!(h.engine.snapshot().program_state.shown_item_ids, ["10"]);
}

#[test]
fn in_one_button_mode_every_forward_key_steps_on_and_back_lands_on_the_last_slide() {
    let mut h = setup();
    h.send(EngineCommand::SetSequential { enabled: true });
    h.load();
    h.send(EngineCommand::NextItem);
    assert_eq!(selection(&h.engine), (Some(10), Some(1), "b"));
    h.send(EngineCommand::NextStep);
    assert_eq!(selection(&h.engine).0, Some(20));
    h.send(EngineCommand::Next);
    h.send(EngineCommand::PrevItem);
    assert_eq!(selection(&h.engine).0, Some(20));
    h.send(EngineCommand::Prev);
    assert_eq!(selection(&h.engine), (Some(10), Some(1), "b"));
}

#[test]
fn without_one_button_mode_next_item_still_skips_the_slides() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::NextItem);
    assert_eq!(selection(&h.engine).0, Some(20));
}
