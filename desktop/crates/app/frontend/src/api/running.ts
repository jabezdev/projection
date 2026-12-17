import { invoke } from './tauri';

export type ScheduledStart = { item_id: string; at_ms: number };
export type RunCommand =
  | { type: 'set_sequential'; payload: { enabled: boolean } }
  | { type: 'set_timers_held'; payload: { held: boolean } }
  | { type: 'set_starts'; payload: { starts: ScheduledStart[] } }
  | { type: 'reset_progress' };

export const runCommand = (command: RunCommand) => invoke('engine_command', { command });
