use super::media::{audio_setup, video_setup};
use super::*;
use protocol::{Layer, MusicSource};

fn opened(directives: &[MediaDirective]) -> Option<&PlaybackState> {
    directives.iter().find_map(|d| match d {
        MediaDirective::Open { playback } => Some(playback),
        _ => None,
    })
}

#[test]
fn cueing_an_audio_item_plays_it_as_music_and_keeps_the_screen() {
    let mut h = audio_setup();
    h.send(EngineCommand::GoToItem { item_id: "10".into() });
    h.take_directives();
    let events = h.send(EngineCommand::GoToItem { item_id: "20".into() });
    assert_eq!(selection(&h.engine).0, Some(10));
    let music = h.music().clone();
    assert_eq!((music.kind, music.volume, music.looping, music.paused), (PlaybackKind::Audio, 40, true, false));
    assert!(opened(&h.take_directives()).is_some_and(|p| p.session_id == music.session_id));
    assert!(events.iter().any(|e| matches!(e, EngineEvent::MusicChanged { music: Some(_), .. })));
    assert!(h.engine.snapshot().playback.is_none());
}

#[test]
fn music_keeps_playing_while_the_service_moves_on() {
    let mut h = audio_setup();
    h.send(EngineCommand::Cue { item_id: "20".into(), index: 0 });
    h.take_directives();
    h.send(EngineCommand::Next);
    h.send(EngineCommand::Next);
    h.send(EngineCommand::GoToItem { item_id: "30".into() });
    assert!(h.take_directives().iter().all(|d| !matches!(d, MediaDirective::Close { .. })));
    assert_eq!(selection(&h.engine).0, Some(30));
    assert!(h.engine.snapshot().music.is_some());
}

#[test]
fn next_and_previous_skip_audio_items() {
    let mut h = audio_setup();
    h.send(EngineCommand::GoToItem { item_id: "10".into() });
    h.send(EngineCommand::NextItem);
    assert_eq!(selection(&h.engine).0, Some(30));
    assert_eq!(h.engine.snapshot().program_state.next_item_id, None);
    h.send(EngineCommand::PrevItem);
    assert_eq!(selection(&h.engine).0, Some(10));
    assert!(h.engine.snapshot().music.is_none());
}

#[test]
fn music_mixes_with_a_video_and_media_commands_reach_the_right_session() {
    let mut h = video_setup();
    h.items().push(SessionItem { song: None, layout: None, background: None, id: "40".into(), title: None, kind: SessionItemKind::Audio { path: "bed.mp3".into(), options: VideoOptions::default() } });
    h.load();
    h.send(EngineCommand::GoToItem { item_id: "20".into() });
    h.send(EngineCommand::Cue { item_id: "40".into(), index: 0 });
    let (video, music) = (h.playback().session_id, h.music().session_id);
    assert_ne!(video, music);
    h.take_directives();
    h.send(EngineCommand::Media { session_id: Some(music), action: MediaAction::SetVolume { volume: 30 } });
    assert_eq!((h.music().volume, h.playback().volume), (30, 100));
    h.send(EngineCommand::Media { session_id: Some(video), action: MediaAction::SetMuted { muted: true } });
    assert!(h.playback().muted && !h.music().muted);
}

#[test]
fn a_library_file_plays_as_looping_music_and_closes_on_request() {
    let mut h = audio_setup();
    h.send(EngineCommand::PlayMusic { source: MusicSource::File { path: "walk-in.mp3".into() } });
    let music = h.music().clone();
    assert_eq!((music.item_id.as_str(), music.path.as_str(), music.looping), ("", "walk-in.mp3", true));
    h.take_directives();
    h.send(EngineCommand::CloseMusic);
    assert_eq!(h.take_directives(), vec![MediaDirective::Close { session_id: music.session_id }]);
    assert!(h.engine.snapshot().music.is_none());
}

#[test]
fn reports_update_the_music_session() {
    let mut h = audio_setup();
    h.send(EngineCommand::Cue { item_id: "20".into(), index: 0 });
    let m = h.music().clone();
    h.report(PlaybackReport { session_id: m.session_id, generation: m.generation, phase: PlaybackPhase::Playing, position_ms: 5_000, duration_ms: Some(60_000), error: None });
    assert_eq!((h.music().phase, h.music().position_ms, h.music().duration_ms), (PlaybackPhase::Playing, 5_000, Some(60_000)));
}

#[test]
fn moving_on_after_clearing_audio_takes_the_music_off() {
    let mut h = audio_setup();
    h.send(EngineCommand::GoToItem { item_id: "10".into() });
    h.send(EngineCommand::Cue { item_id: "20".into(), index: 0 });
    h.send(EngineCommand::ClearLayer { layer: Layer::Audio });
    let session_id = h.music().session_id;
    h.take_directives();
    h.send(EngineCommand::GoToItem { item_id: "30".into() });
    assert!(h.take_directives().contains(&MediaDirective::Close { session_id }));
    assert!(h.engine.snapshot().music.is_none());
    assert!(!h.engine.snapshot().program_state.cleared.audio);
}

#[test]
fn starting_music_brings_back_a_cleared_audio_layer() {
    let mut h = audio_setup();
    h.send(EngineCommand::ClearLayer { layer: Layer::Audio });
    h.send(EngineCommand::Cue { item_id: "20".into(), index: 0 });
    assert!(!h.music().silenced);
    assert!(!h.engine.snapshot().program_state.cleared.audio);
}
