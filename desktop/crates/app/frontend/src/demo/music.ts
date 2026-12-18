import type { AudioPlaylist, AudioRouting, PlaylistPlaybackState } from '../api/audio';
import type { MediaFile, SessionItem } from '../api/models';
import type { MusicSource } from '../api/playback';
import { IDLE_RECORDING_STATUS, type RecordingConfig, type RecordingEntry, type RecordingMarker, type RecordingStatus } from '../api/recording';
import type { UiOnlyEngineEvent, UiOnlyPlayback } from './types';

const DURATION_MS = 180_000;

export class DemoMusic {
  playback: UiOnlyPlayback | null = null;
  playlist: PlaylistPlaybackState | null = null;
  playlists: AudioPlaylist[] = [];
  revision = 0;
  master = 100;
  routing: AudioRouting | null = null;
  recordingConfig: RecordingConfig = { source: { kind: 'input', device: null }, folder: 'Demo recordings', auto_markers: true };
  recordings: RecordingEntry[] = [];
  private recStartedAt: number | null = null;
  private recElapsedBase = 0;
  private recPaused = false;
  private recMarkers: RecordingMarker[] = [];
  private emit: (event: UiOnlyEngineEvent) => void;
  private nextSession: () => number;

  constructor(emit: (event: UiOnlyEngineEvent) => void, nextSession: () => number) {
    this.emit = emit;
    this.nextSession = nextSession;
  }

  publish(): void {
    this.revision++;
    this.emit({ type: 'music_changed', payload: { music: structuredClone(this.playback), playlist: structuredClone(this.playlist), revision: this.revision } });
  }

  play(source: MusicSource, items: SessionItem[], media: MediaFile[]): void {
    const item = source.type === 'item' ? items.find(i => i.id === source.item_id && i.kind.kind === 'audio') : undefined;
    const path = item?.kind.kind === 'audio' ? item.kind.data.path : source.type === 'file' ? source.path : '';
    if (!path) throw new Error('That item is not an audio file in the loaded service.');
    const itemId = source.type === 'item' ? source.item_id : '';
    this.playlist = null;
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

  playPlaylist(playlist: AudioPlaylist, startIndex?: number | null): void {
    const tracks = playlist.tracks.filter(t => t.path.trim());
    if (!tracks.length) throw new Error('Add at least one audio track to this playlist.');
    const order = tracks.map((_, i) => i);
    const current_index = Math.min(tracks.length - 1, Math.max(0, startIndex ?? 0));
    this.playlist = {
      playlist_id: playlist.id,
      name: playlist.name,
      tracks,
      order,
      current_index,
      looping: playlist.looping,
      shuffle: playlist.shuffle,
      crossfade_ms: playlist.crossfade_ms,
    };
    this.openTrack(tracks[order[current_index]].path);
  }

  nextTrack(): void {
    if (!this.playlist) return;
    if (this.playlist.current_index + 1 < this.playlist.order.length) {
      this.playlist.current_index += 1;
    } else if (this.playlist.looping) {
      this.playlist.current_index = 0;
    } else {
      this.close();
      return;
    }
    this.openTrack(this.playlist.tracks[this.playlist.order[this.playlist.current_index]].path);
  }

  prevTrack(): void {
    if (!this.playlist) return;
    if (this.playlist.current_index > 0) this.playlist.current_index -= 1;
    else if (this.playlist.looping) this.playlist.current_index = this.playlist.order.length - 1;
    this.openTrack(this.playlist.tracks[this.playlist.order[this.playlist.current_index]].path);
  }

  jumpTrack(orderIndex: number): void {
    if (!this.playlist || orderIndex < 0 || orderIndex >= this.playlist.order.length) return;
    this.playlist.current_index = orderIndex;
    this.openTrack(this.playlist.tracks[this.playlist.order[orderIndex]].path);
  }

  updatePlaylist(patch: { looping?: boolean | null; shuffle?: boolean | null; crossfade_ms?: number | null }): void {
    if (!this.playlist) return;
    if (patch.looping != null) this.playlist.looping = patch.looping;
    if (patch.shuffle != null) this.playlist.shuffle = patch.shuffle;
    if (patch.crossfade_ms != null) this.playlist.crossfade_ms = patch.crossfade_ms;
    this.publish();
  }

  private openTrack(path: string): void {
    const volume = this.playback?.volume ?? 100;
    const muted = this.playback?.muted ?? false;
    this.playback = {
      session_id: this.nextSession(), generation: 0, item_id: '', path, kind: 'audio',
      paused: false, suspended: false, phase: 'playing', position_ms: 0, duration_ms: DURATION_MS, position_at_ms: Date.now(),
      volume, muted, rate_percent: 100, looping: false, start_ms: 0, end_ms: null, confidence: false, error: null,
    };
    this.publish();
  }

  close(): void {
    if (!this.playback && !this.playlist) return;
    this.playback = null;
    this.playlist = null;
    this.publish();
  }

  recordingStatus(now: number): RecordingStatus {
    if (this.recStartedAt === null && this.recElapsedBase === 0 && !this.recPaused) return IDLE_RECORDING_STATUS;
    const elapsed_ms = this.recElapsedBase + (this.recPaused || this.recStartedAt === null ? 0 : Math.max(0, now - this.recStartedAt));
    return {
      active: true,
      paused: this.recPaused,
      elapsed_ms,
      bytes_written: Math.round((elapsed_ms / 1000) * 192_000),
      level: this.recPaused ? 0.15 : 0.45,
      file_path: 'Demo recordings/demo.wav',
      source_label: this.recordingConfig.source.kind === 'program' ? 'PALTO program audio' : (this.recordingConfig.source.device ?? 'Soundboard USB In'),
      markers: structuredClone(this.recMarkers),
      error: null,
    };
  }

  startRecording(now: number): RecordingStatus {
    this.recStartedAt = now;
    this.recElapsedBase = 0;
    this.recPaused = false;
    this.recMarkers = [];
    return this.recordingStatus(now);
  }

  setRecordingPaused(paused: boolean, now: number): RecordingStatus {
    if (this.recPaused === paused) return this.recordingStatus(now);
    if (paused && this.recStartedAt !== null) {
      this.recElapsedBase += Math.max(0, now - this.recStartedAt);
      this.recStartedAt = null;
    } else if (!paused) {
      this.recStartedAt = now;
    }
    this.recPaused = paused;
    return this.recordingStatus(now);
  }

  addRecordingMarker(label: string, now: number): RecordingStatus {
    const status = this.recordingStatus(now);
    this.recMarkers.push({ at_ms: status.elapsed_ms, label: label.trim() || `Marker ${this.recMarkers.length + 1}`, kind: 'manual' });
    return this.recordingStatus(now);
  }

  stopRecording(now: number): RecordingStatus {
    const status = this.recordingStatus(now);
    if (status.active) {
      const name = `demo-${new Date(now).toISOString().slice(0, 19).replace(/[:T]/g, '-')}.wav`;
      this.recordings.unshift({ file_name: name, path: `Demo recordings/${name}`, bytes: status.bytes_written, duration_ms: status.elapsed_ms, modified_ms: now, markers: status.markers });
    }
    this.recStartedAt = null;
    this.recElapsedBase = 0;
    this.recPaused = false;
    this.recMarkers = [];
    return IDLE_RECORDING_STATUS;
  }
}
