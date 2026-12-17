import type { UiOnlyEngine } from './engine';
import type { UiOnlyProgramState } from './types';
import type { LayerCommand, TimerAction } from '../api/useEngine';
import type { MusicSource } from '../api/playback';
import { runThemeCommand } from './themes';
import { runEmphasis } from './emphasis';
import { refresh, type Handled } from './records';
import { runRunning } from './running';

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
      if (raw && runRunning(engine.store.program_state, raw.type, raw.payload)) { engine.bumpVersion(); engine.persistAndBroadcast(); return { done: true }; }
      if (raw && ['save_theme', 'delete_theme'].includes(raw.type)) {
        runThemeCommand(engine.store, raw.type, raw.payload);
        refresh(engine); return { done: true };
      }
      const cmd = args?.command as { type: string; payload?: { session_id?: number; action?: { type: string; payload?: Record<string, number | boolean> } } } | undefined;
      if (cmd?.type === 'media' && cmd.payload?.action) engine.mediaAction(cmd.payload.action, cmd.payload.session_id);
      if (cmd?.type === 'play_music') engine.music.play((cmd.payload as unknown as { source: MusicSource }).source, engine.items(), engine.store.media);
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
    case 'get_one_button': return { done: true, value: Boolean(engine.store.program_state.sequential) };
    case 'set_one_button': engine.store.program_state.sequential = Boolean(args?.enabled); engine.bumpVersion(); engine.persistAndBroadcast(); return { done: true };
    case 'get_media_autoplay': return { done: true, value: engine.autoplay };
    case 'set_media_autoplay': engine.autoplay = Boolean(args?.enabled); return { done: true };
    default: return { done: false };
  }
}
