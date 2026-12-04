import { useState } from 'react';
import type { SessionItem } from '../../api/models';
import type { ProgramState } from '../../api/useEngine';

export type At = { id: string; step: number };
export type Tally = { live: At | null; ready: At | null; next: At | null; cleared: boolean };

const stepCount = (item: SessionItem) => item.kind.kind === 'text' ? item.kind.data.steps.length
  : item.kind.kind === 'presentation' ? (item.kind.data.slides ?? [item.kind.data.path]).length : 1;

const sameAt = (a: At | null, b: At | null) => a?.id === b?.id && a?.step === b?.step;

function nextAt(items: SessionItem[], at: At | null, nextItemId?: string | null): At | null {
  const item = at && items.find(i => i.id === at.id);
  if (item && at.step + 1 < stepCount(item)) return { id: item.id, step: at.step + 1 };
  return nextItemId ? { id: nextItemId, step: 0 } : null;
}

export function useTally(items: SessionItem[], program: ProgramState | null): Tally {
  const active = program?.active_item_id ? { id: program.active_item_id, step: program.active_step_index ?? 0 } : null;
  const frozen = !!program?.frozen;
  const [held, setHeld] = useState<{ at: At | null } | null>(null);
  if (frozen && !held) setHeld({ at: active });
  if (!frozen && held) setHeld(null);
  const live = frozen && held ? held.at : active;
  const ready = frozen && !sameAt(active, live) ? active : null;
  const next = frozen ? null : nextAt(items, active, program?.next_item_id);
  const cleared = !!program?.cleared?.slide || program?.display === 'clear' || program?.display === 'black' || program?.display === 'logo';
  return { live, ready, next, cleared };
}

export const stepIn = (at: At | null, id: string) => at?.id === id ? at.step : null;
