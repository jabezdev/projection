import type { UiOnlyProgramState } from './types';
import type { ScheduledStart } from '../api/running';

export function runRunning(program: UiOnlyProgramState, type: string, payload?: Record<string, unknown>): boolean {
  switch (type) {
    case 'set_sequential': program.sequential = Boolean(payload?.enabled); return true;
    case 'set_timers_held': program.timers_held = Boolean(payload?.held); return true;
    case 'set_starts': program.starts = [...((payload?.starts as ScheduledStart[] | undefined) ?? [])].sort((a, b) => a.at_ms - b.at_ms); return true;
    case 'reset_progress': program.shown_item_ids = []; return true;
    default: return false;
  }
}

export function markShown(program: UiOnlyProgramState, itemId: string | null) {
  if (!itemId) return;
  const shown = program.shown_item_ids ?? [];
  if (!shown.includes(itemId)) program.shown_item_ids = [...shown, itemId];
}
