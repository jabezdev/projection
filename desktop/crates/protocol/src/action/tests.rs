use serde_json::json;

use super::*;
use crate::{DisplayMode, EngineCommand, EngineSnapshot, MediaAction, PlaybackKind, PlaybackPhase, PlaybackState};

fn snapshot() -> EngineSnapshot {
    EngineSnapshot::default()
}

fn playing(paused: bool) -> EngineSnapshot {
    let mut snapshot = snapshot();
    snapshot.playback = Some(PlaybackState {
        session_id: 1,
        generation: 1,
        item_id: "1".into(),
        path: "clip.mp4".into(),
        kind: PlaybackKind::Video,
        paused,
        suspended: false,
        phase: PlaybackPhase::Playing,
        position_ms: 0,
        duration_ms: None,
        position_at_ms: 0,
        volume: 100,
        muted: false,
        silenced: false,
        rate_percent: 100,
        looping: false,
        start_ms: 0,
        end_ms: None,
        confidence: false,
        error: None,
    });
    snapshot
}

fn run(action: Action, snapshot: &EngineSnapshot) -> Vec<EngineCommand> {
    action.commands(snapshot).unwrap()
}

#[test]
fn every_action_has_one_unique_name_that_matches_its_wire_name() {
    let catalog = catalog();
    let mut ids: Vec<&str> = catalog.iter().map(|info| info.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), catalog.len());
    for info in &catalog {
        let args: Vec<serde_json::Value> = info.params.iter().map(|p| if p.number { json!(1) } else { json!("x") }).collect();
        let action = Action::from_parts(info.id, &args).unwrap();
        assert_eq!(action.id(), info.id);
        assert_eq!(serde_json::to_value(&action).unwrap()["action"], info.id);
    }
}

#[test]
fn a_state_is_set_not_toggled() {
    let mut on_air = snapshot();
    assert!(run(Action::Black { on: Some(false) }, &on_air).is_empty(), "already showing");
    assert!(matches!(run(Action::Black { on: Some(true) }, &on_air).as_slice(), [EngineCommand::ToggleBlack]));
    assert!(matches!(run(Action::Black { on: None }, &on_air).as_slice(), [EngineCommand::ToggleBlack]), "a button still toggles");
    on_air.program_state.display = DisplayMode::Black;
    assert!(run(Action::Black { on: Some(true) }, &on_air).is_empty(), "sending black twice does nothing");
    assert!(matches!(run(Action::Black { on: Some(false) }, &on_air).as_slice(), [EngineCommand::ToggleBlack]));
}

#[test]
fn logo_freeze_and_layers_follow_the_wanted_state() {
    let mut state = snapshot();
    assert!(matches!(run(Action::Logo { on: Some(true) }, &state).as_slice(), [EngineCommand::SetDisplay { display: DisplayMode::Logo }]));
    assert!(run(Action::Logo { on: Some(false) }, &state).is_empty());
    state.program_state.display = DisplayMode::Logo;
    assert!(run(Action::Logo { on: Some(true) }, &state).is_empty());
    assert!(matches!(run(Action::Logo { on: None }, &state).as_slice(), [EngineCommand::SetDisplay { display: DisplayMode::Live }]));
    assert!(matches!(run(Action::Freeze { on: Some(true) }, &state).as_slice(), [EngineCommand::SetFrozen { frozen: true }]));
    state.program_state.frozen = true;
    assert!(run(Action::Freeze { on: Some(true) }, &state).is_empty());
    assert!(matches!(run(Action::Freeze { on: None }, &state).as_slice(), [EngineCommand::SetFrozen { frozen: false }]));
    state.program_state.cleared.background = true;
    assert!(run(Action::ClearBackground { on: Some(true) }, &state).is_empty());
    assert_eq!(run(Action::ClearBackground { on: Some(false) }, &state).len(), 1);
    assert_eq!(run(Action::ClearSlide { on: Some(true) }, &state).len(), 1);
}

#[test]
fn transport_acts_only_when_it_would_change_something() {
    assert!(run(Action::PlayPause, &snapshot()).is_empty());
    assert!(run(Action::Stop, &snapshot()).is_empty());
    assert!(matches!(run(Action::PlayPause, &playing(false)).as_slice(), [EngineCommand::Media { action: MediaAction::Pause, .. }]));
    assert!(matches!(run(Action::PlayPause, &playing(true)).as_slice(), [EngineCommand::Media { action: MediaAction::Play, .. }]));
    assert!(run(Action::Play, &playing(false)).is_empty());
    assert!(run(Action::Pause, &playing(true)).is_empty());
    assert_eq!(run(Action::Stop, &playing(false)).len(), 1);
}

#[test]
fn names_arguments_and_on_off_become_actions() {
    assert_eq!(Action::from_parts("next", &[]).unwrap(), Action::Next);
    assert_eq!(Action::from_parts("prev", &[]).unwrap(), Action::Previous);
    assert_eq!(Action::from_parts("clear", &[]).unwrap(), Action::ClearSlide { on: None });
    assert_eq!(Action::from_parts("black/on", &[]).unwrap(), Action::Black { on: Some(true) });
    assert_eq!(Action::from_parts("freeze/off", &[]).unwrap(), Action::Freeze { on: Some(false) });
    assert_eq!(Action::from_parts("timer_start", &[json!("300")]).unwrap(), Action::TimerStart { seconds: 300 });
    assert_eq!(Action::from_parts("go_to_item", &[json!(12)]).unwrap(), Action::GoToItem { item_id: "12".into() });
    assert_eq!(Action::from_parts("stage_message", &[json!("Wrap up")]).unwrap(), Action::StageMessage { text: "Wrap up".into() });
    assert!(Action::from_parts("explode", &[]).is_err());
    assert!(Action::from_parts("next/on", &[]).is_err());
    assert!(Action::from_parts("timer_start", &[]).is_err());
    assert!(Action::from_parts("timer_start", &[json!("soon")]).is_err());
}

#[test]
fn old_binding_names_are_still_read() {
    let old: Action = serde_json::from_str(r#"{"action":"black"}"#).unwrap();
    assert_eq!(old, Action::Black { on: None });
    let legacy: Action = serde_json::from_str(r#"{"action":"clear"}"#).unwrap();
    assert_eq!(legacy, Action::ClearSlide { on: None });
    let state: Action = serde_json::from_str(r#"{"action":"black","on":true}"#).unwrap();
    assert_eq!(state, Action::Black { on: Some(true) });
    assert_eq!(serde_json::to_string(&Action::Black { on: None }).unwrap(), r#"{"action":"black"}"#);
}

#[test]
fn roles_limit_what_a_device_can_do() {
    assert!(Role::Operator.allows(Access::Operate));
    assert!(Role::Presenter.allows(Access::Navigate) && !Role::Presenter.allows(Access::Operate));
    assert!(!Role::Viewer.allows(Access::Navigate));
    assert_eq!(access_of_command(&EngineCommand::Next), Some(Access::Navigate));
    assert_eq!(access_of_command(&EngineCommand::ToggleBlack), Some(Access::Operate));
    assert_eq!(access_of_command(&EngineCommand::SetBackground { path: "/etc/passwd".into() }), None);
    assert_eq!(access_of_command(&EngineCommand::LoadService { service_id: "1".into() }), None);
    assert_eq!(access_of_command(&EngineCommand::PlayMusic { source: crate::MusicSource::File { path: "x".into() } }), None);
}

#[test]
fn the_digest_summarises_what_is_on_air() {
    let mut state = snapshot();
    state.program_state.display = DisplayMode::Black;
    state.program_state.active_text = "Amazing grace".into();
    let digest = StateDigest::of(&state, 0);
    assert!(digest.black && !digest.logo);
    assert_eq!(digest.text, "Amazing grace");
    assert_eq!(Action::StageMessage { text: "hi".into() }.describe(), "stage_message hi");
    assert_eq!(Action::Black { on: Some(true) }.describe(), "black on");
}
