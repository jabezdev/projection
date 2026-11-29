import { invoke } from '../../../api/tauri';
import type { TimerAction } from '../../../api/useEngine';

type Command = { type: 'stage_timer'; payload: { action: TimerAction } } | { type: 'set_stage_message'; payload: { text: string } };

export const stageCommand = (command: Command) => invoke('engine_command', { command });
