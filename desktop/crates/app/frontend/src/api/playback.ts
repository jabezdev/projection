import { useEffect, useState } from 'react';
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
  | { type: 'set_volume'; payload: { volume: number } }
  | { type: 'set_looping'; payload: { looping: boolean } }
  | { type: 'set_rate'; payload: { rate_percent: number } };
export type MediaDirective =
  | { type: 'open'; playback: PlaybackState }
  | { type: 'play' | 'pause' | 'close'; session_id: number }
  | { type: 'seek'; session_id: number; generation: number; position_ms: number }
  | { type: 'configure'; playback: PlaybackState };
export type MusicSource = { type: 'item'; item_id: string } | { type: 'file'; path: string };
export type MusicCommand = { type: 'play_music'; payload: { source: MusicSource } } | { type: 'close_music' };
export type PlaybackReport = { session_id: number; generation: number; phase: PlaybackPhase; position_ms: number; duration_ms: number | null; error: string | null };
type PlaybackEvent = { type: string; payload: { playback?: PlaybackState | null; music?: PlaybackState | null; revision?: number } };
type Snapshot = { playback?: PlaybackState | null; playback_revision?: number; music?: PlaybackState | null; music_revision?: number };

export const running = (playback: PlaybackState) => !playback.paused && !playback.suspended;

export function sendMedia(sessionId: number, action: MediaAction) {
  return invoke('engine_command', { command: { type: 'media', payload: { session_id: sessionId, action } } });
}

export function playMusic(source: MusicSource) {
  return invoke('engine_command', { command: { type: 'play_music', payload: { source } } satisfies MusicCommand });
}

export function closeMusic() {
  return invoke('engine_command', { command: { type: 'close_music' } satisfies MusicCommand });
}

function useSession(event: string, pick: (payload: PlaybackEvent['payload']) => PlaybackState | null | undefined, fromSnapshot: (snapshot: Snapshot) => [PlaybackState | null | undefined, number | undefined]): PlaybackState | null {
  const [state, setState] = useState<{ playback: PlaybackState | null; revision: number }>({ playback: null, revision: -1 });
  useEffect(() => {
    let disposed = false;
    let cleanup: (() => void) | undefined;
    const accept = (playback: PlaybackState | null, revision: number) => setState(current => revision > current.revision ? { playback, revision } : current);
    void (async () => {
      const unlisten = await listen<PlaybackEvent>('engine:event', ({ payload }) => {
        if (!disposed && payload.type === event) accept(pick(payload.payload) ?? null, payload.payload.revision ?? 0);
      });
      if (disposed) { unlisten(); return; }
      cleanup = unlisten;
      const snapshot = await invoke<Snapshot>('get_engine_snapshot');
      if (!disposed && snapshot) { const [playback, revision] = fromSnapshot(snapshot); accept(playback ?? null, revision ?? 0); }
    })().catch(console.error);
    return () => { disposed = true; cleanup?.(); };
  }, [event, pick, fromSnapshot]);
  return state.playback;
}

const pickPlayback = (payload: PlaybackEvent['payload']) => payload.playback;
const playbackOf = (snapshot: Snapshot): [PlaybackState | null | undefined, number | undefined] => [snapshot.playback, snapshot.playback_revision];
const pickMusic = (payload: PlaybackEvent['payload']) => payload.music;
const musicOf = (snapshot: Snapshot): [PlaybackState | null | undefined, number | undefined] => [snapshot.music, snapshot.music_revision];

export const usePlayback = () => useSession('playback_changed', pickPlayback, playbackOf);
export const useMusic = () => useSession('music_changed', pickMusic, musicOf);
