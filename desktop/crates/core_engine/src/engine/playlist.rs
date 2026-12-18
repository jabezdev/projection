use protocol::{
    AudioPlaylist, EngineEvent, MediaDirective, PlaybackKind, PlaybackPhase, PlaybackReport, PlaybackState, PlaylistPlaybackState,
    MAX_CROSSFADE_MS,
};

use super::*;

const PREV_RESTART_THRESHOLD_MS: u64 = 3_000;

impl Engine {
    pub(super) fn play_music_playlist(
        &mut self,
        playlist: AudioPlaylist,
        start_index: Option<usize>,
        ports: &mut Ports,
        errors: &mut Vec<EngineEvent>,
    ) {
        let tracks: Vec<_> = playlist.tracks.into_iter().filter(|t| !t.path.trim().is_empty()).collect();
        if tracks.is_empty() {
            errors.push(error("music", "Add at least one audio track to this playlist."));
            return;
        }
        let crossfade_ms = playlist.crossfade_ms.min(MAX_CROSSFADE_MS);
        let len = tracks.len();
        let (order, current_index) = build_order(len, playlist.shuffle, start_index, ports.now_ms as u64 ^ self.next_session_id);
        let state = PlaylistPlaybackState {
            playlist_id: playlist.id,
            name: playlist.name,
            tracks,
            order,
            current_index,
            looping: playlist.looping,
            shuffle: playlist.shuffle,
            crossfade_ms,
        };
        let fade = if self.state.music.as_ref().is_some_and(|m| m.running() && m.phase == PlaybackPhase::Playing) {
            crossfade_ms
        } else {
            0
        };
        self.unclear_audio(ports);
        self.playlist_failures = 0;
        self.playlist_advancing_session = None;
        let track_path = state.tracks[state.order[state.current_index]].path.clone();
        self.state.music_playlist = Some(state);
        self.open_playlist_track(track_path, fade, ports);
    }

    pub(super) fn next_music_track(&mut self, ports: &mut Ports, errors: &mut Vec<EngineEvent>) {
        if self.state.music_playlist.is_none() {
            errors.push(error("music", "No walk-in playlist is active."));
            return;
        }
        let fade = self.state.music_playlist.as_ref().map_or(0, |p| p.crossfade_ms);
        self.advance_playlist(fade, ports);
    }

    pub(super) fn prev_music_track(&mut self, ports: &mut Ports, errors: &mut Vec<EngineEvent>) {
        if self.state.music_playlist.is_none() {
            errors.push(error("music", "No walk-in playlist is active."));
            return;
        }
        if let Some(music) = self.state.music.as_mut() {
            if music.position_ms > PREV_RESTART_THRESHOLD_MS {
                session::seek(music, 0, ports);
                return;
            }
        }
        let target = {
            let Some(pl) = self.state.music_playlist.as_mut() else { return };
            if pl.current_index > 0 {
                pl.current_index -= 1;
                Some((pl.tracks[pl.order[pl.current_index]].path.clone(), pl.crossfade_ms))
            } else if pl.looping && pl.order.len() > 1 {
                pl.current_index = pl.order.len() - 1;
                Some((pl.tracks[pl.order[pl.current_index]].path.clone(), pl.crossfade_ms))
            } else {
                None
            }
        };
        match target {
            Some((path, fade)) => {
                self.playlist_failures = 0;
                self.playlist_advancing_session = None;
                self.open_playlist_track(path, fade, ports);
            }
            None => {
                if let Some(music) = self.state.music.as_mut() {
                    session::seek(music, 0, ports);
                }
            }
        }
    }

    pub(super) fn jump_music_track(&mut self, order_index: usize, ports: &mut Ports, errors: &mut Vec<EngineEvent>) {
        let target = {
            let Some(pl) = self.state.music_playlist.as_mut() else {
                errors.push(error("music", "No walk-in playlist is active."));
                return;
            };
            if order_index >= pl.order.len() {
                errors.push(error("music", "That track is not in the active playlist."));
                return;
            }
            pl.current_index = order_index;
            (pl.tracks[pl.order[pl.current_index]].path.clone(), pl.crossfade_ms)
        };
        self.playlist_failures = 0;
        self.playlist_advancing_session = None;
        self.open_playlist_track(target.0, target.1, ports);
    }

    pub(super) fn update_music_playlist(
        &mut self,
        looping: Option<bool>,
        shuffle: Option<bool>,
        crossfade_ms: Option<u32>,
        ports: &Ports,
    ) {
        let Some(pl) = self.state.music_playlist.as_mut() else { return };
        if let Some(looping) = looping {
            pl.looping = looping;
        }
        if let Some(fade) = crossfade_ms {
            pl.crossfade_ms = fade.min(MAX_CROSSFADE_MS);
        }
        if let Some(shuffle) = shuffle {
            if pl.shuffle != shuffle {
                let current_track = pl.order[pl.current_index];
                pl.shuffle = shuffle;
                if shuffle {
                    let (order, index) = build_order(pl.tracks.len(), true, Some(current_track), ports.now_ms as u64 ^ self.next_session_id);
                    pl.order = order;
                    pl.current_index = index;
                } else {
                    pl.order = (0..pl.tracks.len()).collect();
                    pl.current_index = current_track.min(pl.tracks.len().saturating_sub(1));
                }
            }
        }
    }

    pub(super) fn check_playlist_report(&mut self, report: &PlaybackReport, ports: &mut Ports, errors: &mut Vec<EngineEvent>) {
        let Some(pl) = &self.state.music_playlist else { return };
        let Some(music) = &self.state.music else { return };
        if music.session_id != report.session_id {
            return;
        }
        match report.phase {
            PlaybackPhase::Failed => {
                self.playlist_failures += 1;
                let track_title = pl.tracks[pl.order[pl.current_index]].title.clone();
                if self.playlist_failures >= pl.tracks.len() {
                    errors.push(error("music", format!("Could not play '{}'; stopping the playlist.", track_title)));
                    self.close_music(ports);
                } else {
                    errors.push(error("music", format!("Skipped '{}' because it could not be played.", track_title)));
                    self.advance_playlist(0, ports);
                }
            }
            PlaybackPhase::Playing => {
                self.playlist_failures = 0;
                if pl.crossfade_ms == 0 || music.paused || music.suspended || self.playlist_advancing_session == Some(music.session_id) {
                    return;
                }
                let Some(duration_ms) = music.duration_ms else { return };
                let has_next = pl.current_index + 1 < pl.order.len() || pl.looping;
                if !has_next {
                    return;
                }
                let fade = pl.crossfade_ms.min((duration_ms / 3) as u32);
                if fade > 0 && report.position_ms >= duration_ms.saturating_sub(u64::from(fade)) {
                    self.playlist_advancing_session = Some(music.session_id);
                    self.advance_playlist(fade, ports);
                }
            }
            PlaybackPhase::Ended => {
                if self.playlist_advancing_session == Some(music.session_id) {
                    return;
                }
                self.playlist_advancing_session = Some(music.session_id);
                self.advance_playlist(0, ports);
            }
            _ => {}
        }
    }

    fn advance_playlist(&mut self, fade_ms: u32, ports: &mut Ports) {
        let next = {
            let Some(pl) = self.state.music_playlist.as_mut() else { return };
            if pl.current_index + 1 < pl.order.len() {
                pl.current_index += 1;
                Some(pl.tracks[pl.order[pl.current_index]].path.clone())
            } else if pl.looping && !pl.order.is_empty() {
                let last_track = pl.order[pl.current_index];
                if pl.shuffle && pl.order.len() > 1 {
                    let seed = (ports.now_ms as u64).wrapping_add(self.next_session_id.wrapping_mul(31));
                    let (mut order, _) = build_order(pl.tracks.len(), true, None, seed);
                    if order[0] == last_track {
                        order.swap(0, 1);
                    }
                    pl.order = order;
                }
                pl.current_index = 0;
                Some(pl.tracks[pl.order[0]].path.clone())
            } else {
                None
            }
        };
        match next {
            Some(path) => {
                self.playlist_advancing_session = None;
                self.open_playlist_track(path, fade_ms, ports);
            }
            None => self.close_music(ports),
        }
    }

    fn open_playlist_track(&mut self, path: String, fade_ms: u32, ports: &mut Ports) {
        let (volume, muted) = self.state.music.as_ref().map_or((100, false), |m| (m.volume, m.muted));
        if let Some(old) = self.state.music.take() {
            if fade_ms > 0 && old.running() {
                ports.media.send(MediaDirective::CloseFade { session_id: old.session_id, fade_ms });
            } else {
                ports.media.send(MediaDirective::Close { session_id: old.session_id });
            }
        }
        let session_id = self.next_session_id;
        self.next_session_id += 1;
        let music = PlaybackState {
            session_id,
            generation: 0,
            item_id: String::new(),
            path,
            kind: PlaybackKind::Audio,
            paused: false,
            suspended: false,
            phase: PlaybackPhase::Preparing,
            position_ms: 0,
            duration_ms: None,
            position_at_ms: ports.now_ms,
            volume,
            muted,
            silenced: self.state.program_state.cleared.audio,
            rate_percent: 100,
            looping: false,
            start_ms: 0,
            end_ms: None,
            confidence: false,
            error: None,
        };
        if fade_ms > 0 {
            ports.media.send(MediaDirective::OpenFade { playback: music.clone(), fade_ms });
        } else {
            ports.media.send(MediaDirective::Open { playback: music.clone() });
        }
        self.state.music = Some(music);
    }
}

fn build_order(len: usize, shuffle: bool, start_index: Option<usize>, seed: u64) -> (Vec<usize>, usize) {
    let mut order: Vec<usize> = (0..len).collect();
    if !shuffle {
        let current = start_index.unwrap_or(0).min(len.saturating_sub(1));
        return (order, current);
    }
    let mut state = seed | 1;
    for i in (1..len).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let j = (state as usize) % (i + 1);
        order.swap(i, j);
    }
    if let Some(start) = start_index.filter(|&s| s < len) {
        if let Some(pos) = order.iter().position(|&idx| idx == start) {
            order.swap(0, pos);
        }
    }
    (order, 0)
}
