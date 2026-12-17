import { useEffect, useRef } from 'react';
import type { SessionItem } from '../api/models';
import { keyIgnored, keyTrigger, sameTrigger, type InputBindings } from '../api/input';
import type { ProgramState } from '../api/useEngine';
import { jumpStep, targetOf, type Target } from '../song/jump';

type Latest = { bindings: InputBindings | null; items: SessionItem[] | undefined; program: ProgramState | null; onCue: (item: SessionItem, index: number) => void };

export function useSectionKeys(bindings: InputBindings | null, items: SessionItem[] | undefined, program: ProgramState | null, onCue: Latest['onCue']) {
  const latest = useRef<Latest>({ bindings, items, program, onCue });
  const previous = useRef<{ target: Target; at: number } | null>(null);
  useEffect(() => { latest.current = { bindings, items, program, onCue }; });
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (keyIgnored(event)) return;
      const { bindings: map, items: list, program: state, onCue: cue } = latest.current;
      const trigger = keyTrigger(event);
      if (map?.bindings.some(b => sameTrigger(b.trigger, trigger))) return;
      const now = Date.now();
      const target = targetOf({ code: event.code, shift: event.shiftKey, ctrl: event.ctrlKey || event.metaKey, alt: event.altKey }, previous.current, now);
      const item = target && list?.find(i => i.id === state?.active_item_id && i.song);
      const step = item && target ? jumpStep(item, target, state?.active_step_index ?? null) : null;
      if (!item || !target || step === null) return;
      event.preventDefault();
      previous.current = { target, at: now };
      cue(item, step);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);
}
