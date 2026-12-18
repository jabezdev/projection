import { useCallback, useEffect, useRef, useState } from 'react';
import { invoke } from '../../../api/tauri';
import { emptyDrawing, type Drawing } from './drawing';

const SEND_EVERY = 90;

export function useDrawing(shown: Drawing | undefined) {
  const [local, setLocal] = useState<Drawing>(shown ?? emptyDrawing);
  const holding = useRef(false);
  const timer = useRef<number | null>(null);
  const latest = useRef(local);
  useEffect(() => { if (!holding.current) { latest.current = shown ?? emptyDrawing; setLocal(latest.current); } }, [shown]);
  useEffect(() => () => { if (timer.current !== null) window.clearTimeout(timer.current); }, []);
  const send = useCallback(() => {
    timer.current = null;
    void invoke('engine_command', { command: { type: 'set_drawing', payload: { drawing: latest.current } } }).catch(console.error);
  }, []);
  const set = useCallback((next: Drawing, options: { hold?: boolean; now?: boolean } = {}) => {
    holding.current = options.hold ?? false;
    latest.current = next;
    setLocal(next);
    if (options.now) {
      if (timer.current !== null) window.clearTimeout(timer.current);
      send();
    } else if (timer.current === null) timer.current = window.setTimeout(send, SEND_EVERY);
  }, [send]);
  return { drawing: local, set };
}
