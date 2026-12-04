import { invoke } from './tauri';

const command = (type: string, payload?: unknown) => invoke('engine_command', { command: payload === undefined ? { type } : { type, payload } });

export const showEmphasis = (itemId: string, cueId: string) => command('show_emphasis', { item_id: itemId, cue_id: cueId });
export const hideEmphasis = () => command('hide_emphasis');
