import { useEffect, useMemo, useState } from 'react';
import type { LiveService } from '../../api/models';
import { durationOf } from '../lyrics/stream/durations';
import { hasPlan, paceOf, planService, type Pace, type Slot } from '../../service/timing';

export function useRunPlan(live: LiveService | null) {
  const slots = useMemo(() => hasPlan(live) && live ? planService(live, durationOf) : null, [live]);
  const bySlot = useMemo(() => slots && new Map(slots.map(slot => [slot.id, slot])), [slots]);
  return { slots, bySlot };
}

export function usePace(slots: Slot[] | null, activeId: string | null | undefined, since: number | undefined, watching: boolean): Pace | 'waiting' | null {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!slots || !watching) return;
    const timer = window.setInterval(() => setNow(Date.now()), 15_000);
    return () => window.clearInterval(timer);
  }, [slots, watching]);
  if (!slots?.length || !watching || since === undefined) return null;
  const at = Math.max(now, since);
  if (at < slots[0].startMs) return 'waiting';
  return paceOf(slots, activeId, since, at);
}
