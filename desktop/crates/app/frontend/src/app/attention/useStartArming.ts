import { useEffect, useState } from 'react';
import type { LiveService } from '../../api/models';
import { runCommand, type ScheduledStart } from '../../api/running';
import type { ProgramState } from '../../api/useEngine';
import { startKey, startsOf } from '../../service/timing';

const same = (a: ScheduledStart[], b: ScheduledStart[]) => a.length === b.length && a.every((start, i) => startKey(start) === startKey(b[i]));
const NONE: ScheduledStart[] = [];
const NO_KEYS: ReadonlySet<string> = new Set();

export function useStartArming(live: LiveService | null, program: ProgramState | null, onError: (message: string) => void) {
  const [dismissal, setDismissal] = useState<{ serviceId?: string; keys: ReadonlySet<string> }>({ keys: NO_KEYS });
  const dismissed = dismissal.serviceId === live?.service.id ? dismissal.keys : NO_KEYS;
  const armed = program?.starts ?? NONE;
  useEffect(() => {
    if (!live) return;
    const now = Date.now();
    const pending = new Set(armed.map(startKey));
    const wanted = startsOf(live, now, dismissed).filter(start => start.at_ms > now || pending.has(startKey(start))).sort((a, b) => a.at_ms - b.at_ms);
    if (same(wanted, armed)) return;
    void runCommand({ type: 'set_starts', payload: { starts: wanted } }).catch(e => onError(String(e)));
  }, [live, armed, dismissed, onError]);
  return { dismiss: (start: ScheduledStart) => setDismissal(current => ({ serviceId: live?.service.id, keys: new Set(current.serviceId === live?.service.id ? current.keys : NO_KEYS).add(startKey(start)) })) };
}
