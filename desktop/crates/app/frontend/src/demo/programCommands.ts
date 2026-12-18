import type { UiOnlyEngine } from './engine';
import type { UiOnlyProgramState } from './types';
import type { LayerCommand, TimerAction } from '../api/useEngine';
import type { AudioPlaylist, AudioRouting } from '../api/audio';
import { DEFAULT_AUDIO_ROUTING } from '../api/audio';
import type { RecordingConfig } from '../api/recording';
import type { MusicSource } from '../api/playback';
import { runThemeCommand } from './themes';
import { runEmphasis } from './emphasis';
import { refresh, type Handled } from './records';

function stepTimer(timer: NonNullable<UiOnlyProgramState['stage']>['timer'], action: TimerAction, now: number) {
  const remaining = timer ? (timer.running_since_ms == null ? timer.remaining_ms : timer.remaining_ms - (now - timer.running_since_ms)) : 0;
  switch (action.type) {
    case 'start': return { duration_ms: action.duration_ms, remaining_ms: action.duration_ms, running_since_ms: now };
    case 'clear': return null;
    case 'pause': return timer && { ...timer, remaining_ms: remaining, running_since_ms: null };
    case 'resume': return timer && { ...timer, running_since_ms: timer.running_since_ms ?? now };
    case 'adjust': return timer && { ...timer, remaining_ms: timer.remaining_ms + action.delta_ms, duration_ms: Math.max(0, timer.duration_ms + action.delta_ms) };
  }
}

export function runProgramCommand(engine: UiOnlyEngine, command: string, args: Record<string, unknown> | undefined, now: number): Handled {
  switch (command) {
    case 'engine_command': {
      const raw = args?.command as { type: string; payload?: Record<string, unknown> } | undefined;
      if (raw && runEmphasis(engine.store, engine.items(), raw.type, raw.payload, now)) { engine.bumpVersion(); engine.persistAndBroadcast(); return { done: true }; }
      if (raw && ['save_theme', 'delete_theme'].includes(raw.type)) {
        runThemeCommand(engine.store, raw.type, raw.payload);
        refresh(engine); return { done: true };
      }
      const cmd = args?.command as { type: string; payload?: { session_id?: number; action?: { type: string; payload?: Record<string, number | boolean> } } } | undefined;
      if (cmd?.type === 'media' && cmd.payload?.action) engine.mediaAction(cmd.payload.action, cmd.payload.session_id);
      if (cmd?.type === 'play_music') engine.music.play((cmd.payload as unknown as { source: MusicSource }).source, engine.items(), engine.store.media);
      if (cmd?.type === 'play_music_playlist') {
        const p = cmd.payload as unknown as { playlist: AudioPlaylist; start_index?: number | null };
        engine.music.playPlaylist(p.playlist, p.start_index);
      }
      if (cmd?.type === 'next_music_track') engine.music.nextTrack();
      if (cmd?.type === 'prev_music_track') engine.music.prevTrack();
      if (cmd?.type === 'jump_music_track') engine.music.jumpTrack(Number((cmd.payload as unknown as { order_index?: number }).order_index ?? 0));
      if (cmd?.type === 'update_music_playlist') engine.music.updatePlaylist((cmd.payload as unknown as { looping?: boolean; shuffle?: boolean; crossfade_ms?: number }) ?? {});
      if (cmd?.type === 'close_music') engine.music.close();
      if (cmd && ['clear_layer', 'clear_all', 'toggle_black', 'restore_clears', 'set_frozen'].includes(cmd.type)) {
        engine.layers.apply(engine.store.program_state, cmd as unknown as LayerCommand);
        engine.bumpVersion(); engine.persistAndBroadcast();
      }
      if (cmd?.type === 'set_stage_message' || cmd?.type === 'stage_timer') {
        const program = engine.store.program_state;
        const stage = program.stage ?? { message: '', timer: null };
        const payload = cmd.payload as unknown as { text?: string; action?: TimerAction };
        if (cmd.type === 'set_stage_message') stage.message = String(payload.text ?? '').trim();
        else if (payload.action) stage.timer = stepTimer(stage.timer, payload.action, now);
        program.stage = stage;
        engine.bumpVersion(); engine.persistAndBroadcast();
      }
      return { done: true };
    }
    case 'get_master_volume': return { done: true, value: engine.music.master };
    case 'set_master_volume': engine.music.master = Number(args?.volume ?? 100); return { done: true };
    case 'get_audio_devices': return { done: true, value: { outputs: [{ name: 'System speakers', channels: 2, rate: 48000, is_default: true }, { name: 'USB Mixer (4 ch)', channels: 4, rate: 48000, is_default: false }], inputs: [{ name: 'Soundboard USB In', channels: 2, rate: 48000, is_default: true }] } };
    case 'get_audio_routing': return { done: true, value: { routing: engine.music.routing ?? DEFAULT_AUDIO_ROUTING, status: { video: { active_device: engine.music.routing?.video.device ?? 'System speakers', channels: engine.music.routing?.video.device?.includes('4 ch') ? 4 : 2, rate: 48000, fallback: false, unavailable: false }, music: { active_device: engine.music.routing?.music.device ?? 'System speakers', channels: engine.music.routing?.music.device?.includes('4 ch') ? 4 : 2, rate: 48000, fallback: false, unavailable: false } } } };
    case 'set_audio_routing': {
      const routing = (args?.routing as AudioRouting | undefined) ?? DEFAULT_AUDIO_ROUTING;
      engine.music.routing = routing;
      return { done: true, value: { video: { active_device: routing.video.device ?? 'System speakers', channels: routing.video.device?.includes('4 ch') ? 4 : 2, rate: 48000, fallback: false, unavailable: false }, music: { active_device: routing.music.device ?? 'System speakers', channels: routing.music.device?.includes('4 ch') ? 4 : 2, rate: 48000, fallback: false, unavailable: false } } };
    }
    case 'test_audio_bus': return { done: true };
    case 'get_audio_levels': return { done: true, value: { video: 0, music: 0, master: 0 } };
    case 'list_audio_playlists': return { done: true, value: structuredClone(engine.music.playlists) };
    case 'save_audio_playlist': {
      const incoming = args?.playlist as AudioPlaylist;
      const saved: AudioPlaylist = { ...incoming, id: incoming.id || `pl-${now}` };
      const idx = engine.music.playlists.findIndex(p => p.id === saved.id);
      if (idx >= 0) engine.music.playlists[idx] = saved;
      else engine.music.playlists.push(saved);
      return { done: true, value: structuredClone(saved) };
    }
    case 'delete_audio_playlist': {
      const id = String(args?.id ?? '');
      engine.music.playlists = engine.music.playlists.filter(p => p.id !== id);
      return { done: true };
    }
    case 'get_recording_config': return { done: true, value: engine.music.recordingConfig };
    case 'set_recording_config': {
      engine.music.recordingConfig = (args?.recording as RecordingConfig | undefined) ?? engine.music.recordingConfig;
      return { done: true, value: engine.music.recordingConfig };
    }
    case 'get_recording_status': return { done: true, value: engine.music.recordingStatus(now) };
    case 'start_recording': return { done: true, value: engine.music.startRecording(now) };
    case 'set_recording_paused': return { done: true, value: engine.music.setRecordingPaused(Boolean(args?.paused), now) };
    case 'add_recording_marker': return { done: true, value: engine.music.addRecordingMarker(String(args?.label ?? ''), now) };
    case 'stop_recording': return { done: true, value: engine.music.stopRecording(now) };
    case 'list_recordings': return { done: true, value: structuredClone(engine.music.recordings) };
    case 'delete_recording': {
      const name = String(args?.fileName ?? '');
      engine.music.recordings = engine.music.recordings.filter(r => r.file_name !== name);
      return { done: true };
    }
    case 'open_recordings_folder': return { done: true };
    case 'choose_recordings_folder': return { done: true, value: null };
    case 'get_media_autoplay': return { done: true, value: engine.autoplay };
    case 'set_media_autoplay': engine.autoplay = Boolean(args?.enabled); return { done: true };
    default: return { done: false };
  }
}
