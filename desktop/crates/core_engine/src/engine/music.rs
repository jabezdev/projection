use protocol::{
    EngineEvent, LiveSongAudio, MediaDirective, MusicSource, PlaybackKind, PlaybackPhase, PlaybackState, SessionItemKind, VideoOptions,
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

    pub(super) fn play_song_audio(&mut self, item_id: String, audio: &LiveSongAudio, ports: &mut Ports, _errors: &mut Vec<EngineEvent>) {
        let options = VideoOptions {
            looping: audio.looping,
            volume: audio.volume.unwrap_or(100).min(100),
            ..VideoOptions::default()
        };
        self.start_music(item_id, audio.path.clone(), options, ports);
    }

    pub(super) fn follow_song_timings(&mut self, ports: &mut Ports, errors: &mut Vec<EngineEvent>) {
        if self.state.program_state.frozen {
            return;
        }
        let Some(music) = self.state.music.as_ref().filter(|m| !m.paused && m.phase == PlaybackPhase::Playing) else {
            return;
        };
        let pos = music.position_ms;
        let music_path = music.path.clone();
        let Some(item_id) = self.state.program_state.active_item_id.clone() else {
            return;
        };
        let target = {
            let Some(item) = self.state.service.as_ref().and_then(|s| s.item(&item_id)) else {
                return;
            };
            let Some(song) = item.song.as_ref() else {
                return;
            };
            let Some(audio) = song.audio.as_ref().filter(|a| a.follow_lyrics && a.path == music_path) else {
                return;
            };
            let _ = audio;
            if song.step_timings.is_empty() {
                return;
            }
            if self.last_timed_ms.is_some_and(|prev| pos < prev) {
                self.last_timed_ms = song
                    .step_timings
                    .iter()
                    .filter(|t| t.at_ms <= pos)
                    .max_by_key(|t| t.at_ms)
                    .map(|t| t.at_ms);
            }
            song.step_timings
                .iter()
                .filter(|t| t.at_ms <= pos && self.last_timed_ms.is_none_or(|prev| t.at_ms > prev))
                .max_by_key(|t| t.at_ms)
                .cloned()
        };
        if let Some(timing) = target {
            self.last_timed_ms = Some(timing.at_ms);
            if self.state.program_state.active_step_index != Some(timing.step) {
                self.select(Some(item_id), Some(timing.step), false, ports, errors);
            }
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
        self.start_music(item_id, path, options, ports);
    }

    fn start_music(&mut self, item_id: String, path: String, options: VideoOptions, ports: &mut Ports) {
        self.unclear_audio(ports);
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
        if let Some(old) = self.state.music.take() {
            ports.media.send(MediaDirective::Close { session_id: old.session_id });
        }
    }
}
