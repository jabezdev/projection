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
    h.items().push(SessionItem { song: None, background: None, id: "40".into(), title: None, kind: SessionItemKind::Audio { path: "bed.mp3".into(), options: VideoOptions::default() } });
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

fn sample_playlist(looping: bool, shuffle: bool, crossfade_ms: u32) -> protocol::AudioPlaylist {
    protocol::AudioPlaylist {
        id: "pl1".into(),
        name: "Sunday Walk-in".into(),
        tracks: vec![
            protocol::AudioPlaylistTrack { id: "t1".into(), title: "Track 1".into(), path: "a.mp3".into(), media_id: None },
            protocol::AudioPlaylistTrack { id: "t2".into(), title: "Track 2".into(), path: "b.mp3".into(), media_id: None },
            protocol::AudioPlaylistTrack { id: "t3".into(), title: "Track 3".into(), path: "c.mp3".into(), media_id: None },
        ],
        looping,
        shuffle,
        crossfade_ms,
    }
}

#[test]
fn playlist_auto_crossfades_before_track_end_and_preserves_volume() {
    let mut h = audio_setup();
    h.send(EngineCommand::PlayMusicPlaylist { playlist: sample_playlist(true, false, 4_000), start_index: None });
    let first = h.music().clone();
    assert_eq!(first.path, "a.mp3");
    h.send(EngineCommand::Media { session_id: Some(first.session_id), action: MediaAction::SetVolume { volume: 45 } });
    h.take_directives();

    h.report(PlaybackReport { session_id: first.session_id, generation: 0, phase: PlaybackPhase::Playing, position_ms: 50_000, duration_ms: Some(60_000), error: None });
    assert_eq!(h.music().session_id, first.session_id);

    h.report(PlaybackReport { session_id: first.session_id, generation: 0, phase: PlaybackPhase::Playing, position_ms: 56_000, duration_ms: Some(60_000), error: None });
    let directives = h.take_directives();
    assert!(directives.iter().any(|d| matches!(d, MediaDirective::CloseFade { session_id, fade_ms: 4_000 } if *session_id == first.session_id)));
    assert!(directives.iter().any(|d| matches!(d, MediaDirective::OpenFade { playback, fade_ms: 4_000 } if playback.path == "b.mp3" && playback.volume == 45)));
    assert_eq!(h.music().path, "b.mp3");
    assert_eq!(h.music().volume, 45);
    assert_eq!(h.engine.snapshot().music_playlist.as_ref().unwrap().current_index, 1);
}

#[test]
fn playlist_stops_at_end_when_loop_is_off_and_loops_with_no_immediate_repeat_when_shuffled() {
    let mut h = audio_setup();
    h.send(EngineCommand::PlayMusicPlaylist { playlist: sample_playlist(false, false, 0), start_index: Some(2) });
    let last = h.music().clone();
    assert_eq!(last.path, "c.mp3");
    h.take_directives();
    h.report(PlaybackReport { session_id: last.session_id, generation: 0, phase: PlaybackPhase::Ended, position_ms: 60_000, duration_ms: Some(60_000), error: None });
    assert!(h.engine.snapshot().music.is_none());
    assert!(h.engine.snapshot().music_playlist.is_none());

    h.send(EngineCommand::PlayMusicPlaylist { playlist: sample_playlist(true, true, 2_000), start_index: None });
    let pl = h.engine.snapshot().music_playlist.clone().unwrap();
    assert_eq!(pl.order.len(), 3);
    let last_in_cycle = pl.order[2];
    h.send(EngineCommand::JumpMusicTrack { order_index: 2 });
    let at_end = h.music().clone();
    assert_eq!(at_end.path, pl.tracks[last_in_cycle].path);
    h.send(EngineCommand::NextMusicTrack);
    let wrapped = h.engine.snapshot().music_playlist.clone().unwrap();
    assert_eq!(wrapped.current_index, 0);
    assert_ne!(wrapped.order[0], last_in_cycle, "reshuffled loop avoids playing the same track twice in a row");
}

#[test]
fn playlist_skips_failed_tracks_and_toggles_shuffle_without_stopping_current_track() {
    let mut h = audio_setup();
    h.send(EngineCommand::PlayMusicPlaylist { playlist: sample_playlist(false, false, 2_000), start_index: None });
    let first = h.music().clone();
    let events = h.report(PlaybackReport { session_id: first.session_id, generation: 0, phase: PlaybackPhase::Failed, position_ms: 0, duration_ms: None, error: Some("missing".into()) });
    assert!(events.iter().any(|e| matches!(e, EngineEvent::Error { .. })));
    assert_eq!(h.music().path, "b.mp3");

    let playing_session = h.music().session_id;
    h.send(EngineCommand::UpdateMusicPlaylist { looping: Some(true), shuffle: Some(true), crossfade_ms: Some(5_000) });
    assert_eq!(h.music().session_id, playing_session);
    let pl = h.engine.snapshot().music_playlist.as_ref().unwrap();
    assert!(pl.shuffle && pl.looping && pl.crossfade_ms == 5_000);
    assert_eq!(pl.tracks[pl.order[pl.current_index]].path, "b.mp3");

    h.send(EngineCommand::UpdateMusicPlaylist { looping: None, shuffle: Some(false), crossfade_ms: None });
    let pl = h.engine.snapshot().music_playlist.as_ref().unwrap();
    assert_eq!(pl.order, vec![0, 1, 2]);
    assert_eq!(pl.current_index, 1);
}
