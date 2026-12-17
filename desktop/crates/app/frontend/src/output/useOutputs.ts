import { useEffect, useState } from 'react';
import { invoke, isTauri, listen } from '../api/tauri';

export function useOutputsShown(output?: string): boolean {
  const [shown, setShown] = useState(false);
  useEffect(() => {
    let disposed = false;
    let cleanup: (() => void) | undefined;
    let request = 0;
    const refresh = () => {
      const current = ++request;
      void invoke<{ shown: boolean; outputs: Record<string, { shown: boolean }> }>('get_output_displays').then(displays => {
        if (!disposed && current === request) setShown(output ? !!displays.outputs[output]?.shown : displays.shown);
      }).catch(() => {});
    };
    void listen<boolean>('output:shown', ({ payload }) => { if (disposed) return; if (output) refresh(); else { ++request; setShown(payload); } }).then(unlisten => { if (disposed) unlisten(); else cleanup = unlisten; });
    refresh();
    return () => { disposed = true; cleanup?.(); };
  }, [output]);
  return shown;
}

export function useOutputsLoading(): Record<string, boolean> {
  const [loading, setLoading] = useState<Record<string, boolean>>({});
  useEffect(() => {
    if (!isTauri()) return;
    let disposed = false;
    let cleanup: (() => void) | undefined;
    void listen<{ target: string; loading: boolean }>('output:status', ({ payload }) => { if (!disposed) setLoading(old => ({ ...old, [payload.target]: payload.loading })); })
      .then(unlisten => { if (disposed) unlisten(); else cleanup = unlisten; });
    return () => { disposed = true; cleanup?.(); };
  }, []);
  return loading;
}

export function useSubSteps(): number {
  const [count, setCount] = useState(1);
  useEffect(() => {
    if (!isTauri()) return;
    let disposed = false;
    let cleanup: (() => void) | undefined;
    void listen<{ count: number }>('output:sub-steps', ({ payload }) => { if (!disposed) setCount(Math.max(1, payload.count || 1)); })
      .then(unlisten => { if (disposed) unlisten(); else cleanup = unlisten; });
    return () => { disposed = true; cleanup?.(); };
  }, []);
  return count;
}
