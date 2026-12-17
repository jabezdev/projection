use super::*;
use protocol::{Cleared, DisplayMode, Layer};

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

fn visual(h: &Harness) -> (bool, bool, bool, bool, bool) {
    let c = cleared(h);
    (c.background, c.slide, c.graphics, c.lower_third, c.overlays)
}

#[test]
fn clear_hides_text_and_graphics_and_pressing_it_again_undoes_it() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::ClearLayer { layer: Layer::Messages });
    h.send(EngineCommand::ClearAll);
    assert_eq!(cleared(&h), Cleared { messages: true, slide: true, graphics: true, lower_third: true, overlays: true, ..Cleared::default() });
    h.send(EngineCommand::ClearAll);
    assert_eq!(cleared(&h), Cleared { messages: true, ..Cleared::default() });
}

#[test]
fn black_hides_every_visual_layer_and_keeps_audio() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::ToggleBlack);
    assert_eq!(cleared(&h), Cleared { background: true, slide: true, graphics: true, lower_third: true, overlays: true, ..Cleared::default() });
    h.send(EngineCommand::ToggleBlack);
    assert_eq!(cleared(&h), Cleared::default());
}

#[test]
fn jumping_between_black_and_clear_undoes_back_to_where_it_started() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::ClearLayer { layer: Layer::Graphics });
    h.send(EngineCommand::ToggleBlack);
    h.send(EngineCommand::ClearAll);
    assert_eq!(visual(&h), (false, true, true, true, true));
    h.send(EngineCommand::ClearAll);
    assert_eq!(visual(&h), (false, false, true, false, false), "back to graphics off, as before Black");
}

#[test]
fn reaching_a_preset_by_hand_lets_its_key_undo_the_last_step() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::ClearLayer { layer: Layer::Slide });
    h.send(EngineCommand::ClearLayer { layer: Layer::Graphics });
    h.send(EngineCommand::ClearLayer { layer: Layer::LowerThird });
    h.send(EngineCommand::ClearLayer { layer: Layer::Overlays });
    assert_eq!(visual(&h), (false, true, true, true, true));
    h.send(EngineCommand::ClearAll);
    assert_eq!(visual(&h), (false, true, true, true, false));
}

#[test]
fn black_holds_through_navigation_and_clear_lets_a_new_slide_show() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::ToggleBlack);
    h.send(EngineCommand::NextStep);
    h.send(EngineCommand::GoToItem { item_id: "30".into() });
    assert_eq!(visual(&h), (true, true, true, true, true));
    h.send(EngineCommand::ToggleBlack);
    h.send(EngineCommand::ClearAll);
    h.send(EngineCommand::GoToItem { item_id: "10".into() });
    assert_eq!(visual(&h), (false, false, true, false, true));
}

#[test]
fn the_old_black_display_command_now_means_the_black_preset() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::SetDisplay { display: DisplayMode::Black });
    assert_eq!(h.engine.snapshot().program_state.display, DisplayMode::Live);
    assert_eq!(visual(&h), (true, true, true, true, true));
    h.send(EngineCommand::SetDisplay { display: DisplayMode::Black });
    assert_eq!(visual(&h), (true, true, true, true, true));
}

#[test]
fn lower_third_and_overlays_toggle_and_sub_steps_reset_on_navigation() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::ClearLayer { layer: Layer::LowerThird });
    h.send(EngineCommand::ClearLayer { layer: Layer::Overlays });
    assert!(cleared(&h).lower_third && cleared(&h).overlays);
    h.send(EngineCommand::StepSubSlide { delta: 2 });
    assert_eq!(h.engine.snapshot().program_state.output_sub_step, 2);
    h.send(EngineCommand::StepSubSlide { delta: -1 });
    assert_eq!(h.engine.snapshot().program_state.output_sub_step, 1);
    h.send(EngineCommand::NextStep);
    assert_eq!(h.engine.snapshot().program_state.output_sub_step, 0);
    assert!(!cleared(&h).lower_third);
    assert!(cleared(&h).overlays);
}

#[test]
fn clearing_audio_silences_the_session_without_touching_its_own_mute() {
    let mut h = audio_setup();
    h.send(EngineCommand::GoToItem { item_id: "20".into() });
    h.take_directives();
    h.send(EngineCommand::ClearLayer { layer: Layer::Audio });
    assert!(h.music().silenced && !h.music().muted);
    assert!(matches!(h.take_directives().as_slice(), [MediaDirective::Configure { playback }] if playback.silenced));
    h.send(EngineCommand::RestoreClears);
    assert!(!h.music().silenced);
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
