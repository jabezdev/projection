use super::*;
use protocol::{Cleared, Layer};

use super::media::{audio_setup, video_setup};

fn cleared(h: &Harness) -> Cleared {
    h.engine.snapshot().program_state.cleared
}

#[test]
fn a_layer_key_toggles_its_layer() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::ClearLayer { layer: Layer::Slide });
    assert_eq!(cleared(&h), Cleared { slide: true, ..Cleared::default() });
    h.send(EngineCommand::ClearLayer { layer: Layer::Slide });
    assert_eq!(cleared(&h), Cleared::default());
}

#[test]
fn clear_all_keeps_messages_and_restore_brings_back_what_was_on() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::ClearLayer { layer: Layer::Messages });
    h.send(EngineCommand::ClearAll);
    assert_eq!(cleared(&h), Cleared { messages: true, ..Cleared::ALL });
    assert!(h.engine.snapshot().program_state.can_restore);
    h.send(EngineCommand::RestoreClears);
    assert_eq!(cleared(&h), Cleared { messages: true, ..Cleared::default() });
    assert!(!h.engine.snapshot().program_state.can_restore);
}

#[test]
fn a_new_slide_brings_the_words_back_and_a_new_item_brings_everything_back() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::ClearAll);
    h.send(EngineCommand::NextStep);
    assert_eq!(cleared(&h), Cleared { slide: false, ..Cleared::ALL });
    assert!(!h.engine.snapshot().program_state.can_restore);
    h.send(EngineCommand::ClearLayer { layer: Layer::Messages });
    h.send(EngineCommand::GoToItem { item_id: "30".into() });
    assert_eq!(cleared(&h), Cleared { messages: true, graphics: true, ..Cleared::default() });
}

#[test]
fn clearing_audio_silences_the_session_without_touching_its_own_mute() {
    let mut h = audio_setup();
    h.send(EngineCommand::GoToItem { item_id: "20".into() });
    h.take_directives();
    h.send(EngineCommand::ClearLayer { layer: Layer::Audio });
    assert!(h.playback().silenced && !h.playback().muted);
    assert!(matches!(h.take_directives().as_slice(), [MediaDirective::Configure { playback }] if playback.silenced));
    h.send(EngineCommand::RestoreClears);
    assert!(!h.playback().silenced);
}

#[test]
fn media_cued_while_frozen_waits_until_the_freeze_ends() {
    let mut h = video_setup();
    h.send(EngineCommand::SetFrozen { frozen: true });
    h.send(EngineCommand::GoToItem { item_id: "20".into() });
    assert!(h.playback().suspended);
    let session_id = h.playback().session_id;
    h.take_directives();
    h.send(EngineCommand::SetDisplay { display: DisplayMode::Clear });
    assert!(h.playback().suspended, "a display change does not end the freeze");
    h.send(EngineCommand::SetFrozen { frozen: false });
    assert!(h.playback().running());
    assert_eq!(h.take_directives(), vec![MediaDirective::Play { session_id }]);
}

#[test]
fn media_already_on_air_keeps_playing_through_a_freeze() {
    let mut h = video_setup();
    h.send(EngineCommand::GoToItem { item_id: "20".into() });
    h.take_directives();
    h.send(EngineCommand::SetFrozen { frozen: true });
    assert!(h.playback().running());
    assert!(h.take_directives().is_empty());
}
