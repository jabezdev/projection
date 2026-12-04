import type { MotionState } from '../api/motion';
import type { SessionItem } from '../api/models';
import type { ProgramState } from '../api/useEngine';
import type { UiOnlyStore } from './types';
import { demoThemes } from './themes';

const showing = (motion: MotionState | undefined, now: number) =>
  !!motion?.theme_id && motion.region !== 'out' && !(motion.out_at_ms !== undefined && now >= motion.out_at_ms);

export function runEmphasis(store: UiOnlyStore, items: SessionItem[], type: string, payload: Record<string, unknown> = {}, now = Date.now()): boolean {
  const program: ProgramState = store.program_state;
  const hide = () => { if (program.motion && showing(program.motion, now)) program.motion = { ...program.motion, region: 'out', region_started_ms: now, out_at_ms: undefined }; };
  if (type === 'hide_emphasis') { hide(); return true; }
  if (type !== 'show_emphasis') return false;
  const itemId = String(payload.item_id), cueId = String(payload.cue_id);
  const cue = items.find(i => i.id === itemId)?.song?.cues?.find(c => c.cue.id === cueId)?.cue;
  if (!cue) return true;
  const cleared = program.cleared?.graphics ?? false;
  if (!cleared && program.motion?.cue_id === cueId && program.motion.item_id === itemId && showing(program.motion, now)) { hide(); return true; }
  const template = demoThemes(store)[cue.themeId]?.motion;
  if (!template) return true;
  if (cleared && program.cleared) { program.cleared = { ...program.cleared, graphics: false }; program.can_restore = false; }
  const outAt = cue.autoOutMs !== undefined ? now + Math.round(template.durationIn * 1000) + cue.autoOutMs : undefined;
  program.motion = { theme_id: cue.themeId, cue_id: cue.id, item_id: itemId, region: 'in', region_started_ms: now, ...(outAt !== undefined ? { out_at_ms: outAt } : {}), fields: { ...cue.fields } };
  return true;
}
