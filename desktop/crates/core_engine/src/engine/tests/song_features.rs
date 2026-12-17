use super::*;
use protocol::{LiveSong, LiveSongAudio, StepTiming};

#[test]
fn per_section_backgrounds_override_and_restore_the_song_background() {
    let mut h = setup();
    h.items()[0].background = Some("shader:gradient".into());
    h.items()[0].kind = SessionItemKind::text(vec!["Verse".into(), "Chorus".into(), "Bridge".into()]);
    h.items()[0].song = Some(LiveSong {
        song_id: "s".into(),
        version_id: "v1".into(),
        title: "Song".into(),
        step_backgrounds: vec![None, Some("shader:aurora".into()), None],
        ..Default::default()
    });
    h.load();
    assert_eq!(h.engine.snapshot().program_state.background.as_ref().map(|b| b.path.as_str()), Some("shader:gradient"));
    h.send(EngineCommand::Next);
    assert_eq!(h.engine.snapshot().program_state.background.as_ref().map(|b| b.path.as_str()), Some("shader:aurora"));
    h.send(EngineCommand::Next);
    assert_eq!(h.engine.snapshot().program_state.background.as_ref().map(|b| b.path.as_str()), Some("shader:gradient"));
}

#[test]
fn song_audio_autoplays_and_timed_lyrics_advance_without_fighting_manual_jumps() {
    let mut h = setup();
    h.items()[0].kind = SessionItemKind::text(vec!["Slide 1".into(), "Slide 2".into(), "Slide 3".into()]);
    h.items()[0].song = Some(LiveSong {
        song_id: "s".into(),
        version_id: "v1".into(),
        title: "Timed".into(),
        audio: Some(LiveSongAudio {
            path: "/audio/backing.mp3".into(),
            autoplay: true,
            looping: false,
            volume: Some(80),
            follow_lyrics: true,
        }),
        step_timings: vec![
            StepTiming { step: 0, at_ms: 0 },
            StepTiming { step: 1, at_ms: 5_000 },
            StepTiming { step: 2, at_ms: 10_000 },
        ],
        ..Default::default()
    });
    h.load();
    let music = h.engine.snapshot().music.clone().expect("attached audio autoplays");
    assert_eq!((music.path.as_str(), music.volume), ("/audio/backing.mp3", 80));

    let report = |pos: u64| PlaybackReport {
        session_id: music.session_id,
        generation: music.generation,
        phase: PlaybackPhase::Playing,
        position_ms: pos,
        duration_ms: Some(30_000),
        error: None,
    };
    h.report(report(5_200));
    assert_eq!(h.engine.snapshot().program_state.active_step_index, Some(1));

    h.send(EngineCommand::Cue { item_id: "10".into(), index: 2 });
    assert_eq!(h.engine.snapshot().program_state.active_step_index, Some(2));
    h.report(report(6_000));
    assert_eq!(h.engine.snapshot().program_state.active_step_index, Some(2), "manual jump is respected until next cue");

    h.report(report(10_500));
    assert_eq!(h.engine.snapshot().program_state.active_step_index, Some(2));
}
