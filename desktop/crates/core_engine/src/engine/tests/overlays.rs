use protocol::{
    AnnouncementControl, AudienceMessageRequest, EngineCommand, Layer, MessagePosition, MessageSeverity, MessageStyle,
    OverlayTargets,
};

use super::*;

fn request(id: &str, text: &str, duration_ms: u64) -> AudienceMessageRequest {
    AudienceMessageRequest {
        id: id.into(),
        text: text.into(),
        style: MessageStyle::Banner,
        position: MessagePosition::Top,
        severity: MessageSeverity::Notice,
        duration_ms,
        ticker_passes: 0,
        ticker_speed: 120,
        targets: OverlayTargets::AudienceOnly,
    }
}

fn tick(h: &mut Harness) -> Vec<EngineEvent> {
    let (engine, mut ports) = h.ports();
    engine.tick(&mut ports)
}

#[test]
fn audience_messages_queue_auto_expire_and_promote_next() {
    let mut h = setup();
    h.now_ms = 10_000;
    h.send(EngineCommand::ShowAudienceMessage { message: request("m1", "Parent #42", 5_000), immediate: false });
    h.send(EngineCommand::ShowAudienceMessage { message: request("m2", "Parent #18", 4_000), immediate: false });

    let program = &h.engine.snapshot().program_state;
    assert_eq!(program.audience_message.as_ref().unwrap().text, "Parent #42");
    assert_eq!(program.audience_message.as_ref().unwrap().expires_at_ms, Some(15_000));
    assert_eq!(program.audience_queue.len(), 1);
    assert_eq!(program.audience_queue[0].text, "Parent #18");

    h.now_ms = 14_999;
    assert!(tick(&mut h).is_empty());

    h.now_ms = 15_000;
    let events = tick(&mut h);
    assert!(!events.is_empty());
    let program = &h.engine.snapshot().program_state;
    assert_eq!(program.audience_message.as_ref().unwrap().text, "Parent #18");
    assert_eq!(program.audience_message.as_ref().unwrap().expires_at_ms, Some(19_000));
    assert!(program.audience_queue.is_empty());

    h.now_ms = 19_000;
    tick(&mut h);
    assert!(h.engine.snapshot().program_state.audience_message.is_none());
}

#[test]
fn immediate_message_replaces_active_and_unclears_messages_layer() {
    let mut h = setup();
    h.send(EngineCommand::ClearLayer { layer: Layer::Messages });
    assert!(h.engine.snapshot().program_state.cleared.messages);

    h.send(EngineCommand::ShowAudienceMessage { message: request("m1", "First", 0), immediate: false });
    assert!(!h.engine.snapshot().program_state.cleared.messages);

    h.send(EngineCommand::ShowAudienceMessage { message: request("m2", "Urgent", 0), immediate: true });
    assert_eq!(h.engine.snapshot().program_state.audience_message.as_ref().unwrap().text, "Urgent");
    assert!(h.engine.snapshot().program_state.audience_queue.is_empty());

    h.send(EngineCommand::DismissAudienceMessage);
    assert!(h.engine.snapshot().program_state.audience_message.is_none());
}

#[test]
fn props_respect_lock_and_auto_clear_deadlines() {
    let mut h = setup();
    h.now_ms = 5_000;
    h.send(EngineCommand::SetPropActive { prop_id: "logo".into(), active: true, locked: true, auto_clear_ms: None });
    h.send(EngineCommand::SetPropActive { prop_id: "wifi".into(), active: true, locked: false, auto_clear_ms: Some(10_000) });
    assert_eq!(h.engine.snapshot().program_state.active_props.len(), 2);

    h.send(EngineCommand::ClearProps { include_locked: false });
    let props = &h.engine.snapshot().program_state.active_props;
    assert_eq!(props.len(), 1);
    assert_eq!(props[0].prop_id, "logo");

    h.send(EngineCommand::SetPropActive { prop_id: "strap".into(), active: true, locked: false, auto_clear_ms: Some(3_000) });
    h.now_ms = 8_000;
    tick(&mut h);
    let props = &h.engine.snapshot().program_state.active_props;
    assert_eq!(props.len(), 1);
    assert_eq!(props[0].prop_id, "logo");

    h.send(EngineCommand::ClearProps { include_locked: true });
    assert!(h.engine.snapshot().program_state.active_props.is_empty());
}

#[test]
fn announcement_loops_rotate_pause_resume_and_stop_on_cue_only_for_main_audience() {
    let mut h = setup();
    h.load();
    h.now_ms = 1_000;
    h.send(EngineCommand::StartAnnouncement {
        loop_id: "main-loop".into(),
        slide_count: 3,
        interval_ms: 5_000,
        slide_durations_ms: vec![4_000, 6_000, 5_000],
        shuffle: false,
        stop_on_cue: true,
        targets: OverlayTargets::AudienceOnly,
    });
    h.send(EngineCommand::StartAnnouncement {
        loop_id: "lobby-loop".into(),
        slide_count: 2,
        interval_ms: 8_000,
        slide_durations_ms: vec![],
        shuffle: false,
        stop_on_cue: true,
        targets: OverlayTargets::Selected(vec!["output-3".into()]),
    });

    h.now_ms = 5_000;
    tick(&mut h);
    let main = h.engine.snapshot().program_state.announcements.iter().find(|a| a.loop_id == "main-loop").unwrap();
    assert_eq!(main.slide_index, 1);
    assert_eq!(main.next_advance_at_ms, Some(11_000));

    h.send(EngineCommand::AnnouncementAction { loop_id: "main-loop".into(), action: AnnouncementControl::Pause });
    h.now_ms = 12_000;
    tick(&mut h);
    let main = h.engine.snapshot().program_state.announcements.iter().find(|a| a.loop_id == "main-loop").unwrap();
    assert_eq!(main.slide_index, 1);
    assert!(!main.playing);

    h.send(EngineCommand::AnnouncementAction { loop_id: "main-loop".into(), action: AnnouncementControl::Next });
    assert_eq!(h.engine.snapshot().program_state.announcements.iter().find(|a| a.loop_id == "main-loop").unwrap().slide_index, 2);

    h.send(EngineCommand::NextStep);
    let ids: Vec<_> = h.engine.snapshot().program_state.announcements.iter().map(|a| a.loop_id.as_str()).collect();
    assert_eq!(ids, vec!["lobby-loop"], "main announcement stops on cue while lobby loop keeps running");
}
