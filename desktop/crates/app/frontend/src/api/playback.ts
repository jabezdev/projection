import { useEffect, useState } from 'react';
import type { AudioPlaylist, PlaylistPlaybackState } from './audio';
import { invoke, listen } from './tauri';

export type PlaybackPhase = 'preparing' | 'ready' | 'playing' | 'paused' | 'ended' | 'failed';
export type PlaybackState = {
  session_id: number; generation: number; item_id: string; path: string; kind: 'video' | 'audio';
  paused: boolean; suspended: boolean; phase: PlaybackPhase;
  position_ms: number; duration_ms: number | null; position_at_ms: number;
  volume: number; muted: boolean; silenced?: boolean; rate_percent: number; looping: boolean;
  start_ms: number; end_ms: number | null; confidence: boolean; error: string | null;
};
export type MediaAction =
  | { type: 'play' } | { type: 'pause' } | { type: 'stop' }
  | { type: 'seek'; payload: { position_ms: number } }
  | { type: 'set_muted'; payload: { muted: boolean } }
  | { type: 'set_volume'; payload: { volume: number } };
export type MediaDirective =
  | { type: 'open'; playback: PlaybackState }
  | { type: 'open_fade'; playback: PlaybackState; fade_ms: number }
  | { type: 'play' | 'pause' | 'close'; session_id: number }
  | { type: 'close_fade'; session_id: number; fade_ms: number }
  | { type: 'seek'; session_id: number; generation: number; position_ms: number }
  | { type: 'configure'; playback: PlaybackState };
export type MusicSource = { type: 'item'; item_id: string } | { type: 'file'; path: string };
export type MusicCommand =
  | { type: 'play_music'; payload: { source: MusicSource } }
  | { type: 'play_music_playlist'; payload: { playlist: AudioPlaylist; start_index?: number | null } }
  | { type: 'next_music_track' }
  | { type: 'prev_music_track' }
  | { type: 'jump_music_track'; payload: { order_index: number } }
  | { type: 'update_music_playlist'; payload: { looping?: boolean | null; shuffle?: boolean | null; crossfade_ms?: number | null } }
  | { type: 'close_music' };
export type PlaybackReport = { session_id: number; generation: number; phase: PlaybackPhase; position_ms: number; duration_ms: number | null; error: string | null };
type PlaybackEvent = { type: string; payload: { playback?: PlaybackState | null; music?: PlaybackState | null; playlist?: PlaylistPlaybackState | null; revision?: number } };
type Snapshot = { playback?: PlaybackState | null; playback_revision?: number; music?: PlaybackState | null; music_revision?: number; music_playlist?: PlaylistPlaybackState | null };

export const running = (playback: PlaybackState) => !playback.paused && !playback.suspended;

export function sendMedia(sessionId: number, action: MediaAction) {
  return invoke('engine_command', { command: { type: 'media', payload: { session_id: sessionId, action } } });
}

export function playMusic(source: MusicSource) {
  return invoke('engine_command', { command: { type: 'play_music', payload: { source } } satisfies MusicCommand });
}

export function playMusicPlaylist(playlist: AudioPlaylist, startIndex?: number) {
  return invoke('engine_command', { command: { type: 'play_music_playlist', payload: { playlist, start_index: startIndex ?? null } } satisfies MusicCommand });
}

export function nextMusicTrack() {
  return invoke('engine_command', { command: { type: 'next_music_track' } satisfies MusicCommand });
}

export function prevMusicTrack() {
  return invoke('engine_command', { command: { type: 'prev_music_track' } satisfies MusicCommand });
}

export function jumpMusicTrack(orderIndex: number) {
  return invoke('engine_command', { command: { type: 'jump_music_track', payload: { order_index: orderIndex } } satisfies MusicCommand });
}

export function updateMusicPlaylist(patch: { looping?: boolean; shuffle?: boolean; crossfade_ms?: number }) {
  return invoke('engine_command', { command: { type: 'update_music_playlist', payload: patch } satisfies MusicCommand });
}

export function closeMusic() {
  return invoke('engine_command', { command: { type: 'close_music' } satisfies MusicCommand });
}

export function usePlayback(): PlaybackState | null {
  const [state, setState] = useState<{ playback: PlaybackState | null; revision: number }>({ playback: null, revision: -1 });
  useEffect(() => {
    let disposed = false;
    let cleanup: (() => void) | undefined;
    const accept = (playback: PlaybackState | null, revision: number) => setState(current => revision > current.revision ? { playback, revision } : current);
    void (async () => {
      const unlisten = await listen<PlaybackEvent>('engine:event', ({ payload }) => {
        if (!disposed && payload.type === 'playback_changed') accept(payload.payload.playback ?? null, payload.payload.revision ?? 0);
      });
      if (disposed) { unlisten(); return; }
      cleanup = unlisten;
      const snapshot = await invoke<Snapshot>('get_engine_snapshot');
      if (!disposed && snapshot) accept(snapshot.playback ?? null, snapshot.playback_revision ?? 0);
    })().catch(console.error);
    return () => { disposed = true; cleanup?.(); };
  }, []);
  return state.playback;
}

export function useMusicState(): { music: PlaybackState | null; playlist: PlaylistPlaybackState | null } {
  const [state, setState] = useState<{ music: PlaybackState | null; playlist: PlaylistPlaybackState | null; revision: number }>({
    music: null,
    playlist: null,
    revision: -1,
  });
  useEffect(() => {
    let disposed = false;
    let cleanup: (() => void) | undefined;
    const accept = (music: PlaybackState | null, playlist: PlaylistPlaybackState | null, revision: number) =>
      setState(current => revision > current.revision ? { music, playlist, revision } : current);
    void (async () => {
      const unlisten = await listen<PlaybackEvent>('engine:event', ({ payload }) => {
        if (!disposed && payload.type === 'music_changed') {
          accept(payload.payload.music ?? null, payload.payload.playlist ?? null, payload.payload.revision ?? 0);
        }
      });
      if (disposed) { unlisten(); return; }
      cleanup = unlisten;
      const snapshot = await invoke<Snapshot>('get_engine_snapshot');
      if (!disposed && snapshot) accept(snapshot.music ?? null, snapshot.music_playlist ?? null, snapshot.music_revision ?? 0);
    })().catch(console.error);
    return () => { disposed = true; cleanup?.(); };
  }, []);
  return { music: state.music, playlist: state.playlist };
}
