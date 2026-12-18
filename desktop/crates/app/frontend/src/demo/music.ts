import type { AudioRouting } from '../api/audio';
import type { MediaFile, SessionItem } from '../api/models';
import type { MusicSource } from '../api/playback';
import type { UiOnlyEngineEvent, UiOnlyPlayback } from './types';

const DURATION_MS = 180_000;

export class DemoMusic {
  playback: UiOnlyPlayback | null = null;
  revision = 0;
  master = 100;
  routing: AudioRouting | null = null;
  private emit: (event: UiOnlyEngineEvent) => void;
  private nextSession: () => number;

  constructor(emit: (event: UiOnlyEngineEvent) => void, nextSession: () => number) {
    this.emit = emit;
    this.nextSession = nextSession;
  }

  publish(): void {
    this.revision++;
    this.emit({ type: 'music_changed', payload: { music: structuredClone(this.playback), revision: this.revision } });
  }

  play(source: MusicSource, items: SessionItem[], media: MediaFile[]): void {
    const item = source.type === 'item' ? items.find(i => i.id === source.item_id && i.kind.kind === 'audio') : undefined;
    const path = item?.kind.kind === 'audio' ? item.kind.data.path : source.type === 'file' ? source.path : '';
    if (!path) throw new Error('That item is not an audio file in the loaded service.');
    const itemId = source.type === 'item' ? source.item_id : '';
    const current = this.playback;
    if (current && current.item_id === itemId && current.path === path) {
      if (current.paused) { current.paused = false; current.phase = 'playing'; current.position_at_ms = Date.now(); this.publish(); }
      return;
    }
    const options = item?.kind.kind === 'audio' ? item.kind.data.options ?? {} : { looping: true };
    const start = Number((options as { start_ms?: number }).start_ms ?? 0);
    this.playback = {
      session_id: this.nextSession(), generation: 0, item_id: itemId, path, kind: 'audio',
      paused: false, suspended: false, phase: 'playing', position_ms: start, duration_ms: media.some(m => m.path === path) || item ? DURATION_MS : null, position_at_ms: Date.now(),
      volume: Number((options as { volume?: number }).volume ?? 100), muted: false, rate_percent: 100, looping: Boolean((options as { looping?: boolean }).looping),
      start_ms: start, end_ms: null, confidence: false, error: null,
    };
    this.publish();
  }

  close(): void {
    if (!this.playback) return;
    this.playback = null;
    this.publish();
  }
}
