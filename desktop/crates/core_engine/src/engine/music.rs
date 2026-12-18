use protocol::{
    EngineEvent, MediaDirective, MusicSource, PlaybackKind, PlaybackPhase, PlaybackState, SessionItemKind, VideoOptions,
};

use super::session::apply_options;
use super::*;

impl Engine {
    pub(super) fn audio_item(&self, item_id: &str) -> Option<(String, VideoOptions)> {
        match &self.state.service.as_ref()?.item(item_id)?.kind {
            SessionItemKind::Audio { path, options } => Some((path.clone(), options.clone())),
            _ => None,
        }
    }

    pub(super) fn play_music(&mut self, source: MusicSource, ports: &mut Ports, errors: &mut Vec<EngineEvent>) {
        let (item_id, path, options) = match source {
            MusicSource::Item { item_id } => match self.audio_item(&item_id) {
                Some((path, options)) => (item_id, path, options),
                None => {
                    errors.push(error("music", "That item is not an audio file in the loaded service."));
                    return;
                }
            },
            MusicSource::File { path } => (String::new(), path, VideoOptions { looping: true, ..VideoOptions::default() }),
        };
        if path.trim().is_empty() {
            errors.push(error("music", "Choose an audio file to play."));
            return;
        }
        self.unclear_audio(ports);
        self.state.music_playlist = None;
        self.playlist_advancing_session = None;
        self.playlist_failures = 0;
        if let Some(music) = self.state.music.as_mut().filter(|m| m.item_id == item_id && m.path == path) {
            if music.paused {
                if music.phase == PlaybackPhase::Ended {
                    let start = music.start_ms;
                    session::seek(music, start, ports);
                }
                music.paused = false;
                ports.media.send(MediaDirective::Play { session_id: music.session_id });
            }
            return;
        }
        self.close_music(ports);
        let session_id = self.next_session_id;
        self.next_session_id += 1;
        let mut music = PlaybackState {
            session_id,
            generation: 0,
            item_id,
            path,
            kind: PlaybackKind::Audio,
            paused: false,
            suspended: false,
            phase: PlaybackPhase::Preparing,
            position_ms: options.start_ms,
            duration_ms: None,
            position_at_ms: ports.now_ms,
            volume: 100,
            muted: false,
            silenced: self.state.program_state.cleared.audio,
            rate_percent: 100,
            looping: false,
            start_ms: 0,
            end_ms: None,
            confidence: false,
            error: None,
        };
        apply_options(&mut music, &options);
        music.confidence = false;
        ports.media.send(MediaDirective::Open { playback: music.clone() });
        self.state.music = Some(music);
    }

    pub(super) fn close_music(&mut self, ports: &mut Ports) {
        self.state.music_playlist = None;
        self.playlist_advancing_session = None;
        self.playlist_failures = 0;
        if let Some(old) = self.state.music.take() {
            ports.media.send(MediaDirective::Close { session_id: old.session_id });
        }
    }
}
