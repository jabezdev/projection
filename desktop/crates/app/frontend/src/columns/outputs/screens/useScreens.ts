import { useCallback, useEffect, useState } from 'react';
import { invoke, listen } from '../../../api/tauri';
import type { OutputGeometry, TestPattern } from '../../../output/outputs';

export type Pair = [number, number];
export type Output = string;
export type OutputDisplay = {
  monitor: number | null;
  shown: boolean;
  suspended?: boolean;
  fullscreen: boolean;
  size: Pair | null;
  aspect: Pair | null;
  geometry?: OutputGeometry | null;
  decorations?: boolean;
  allowOperatorFullscreen?: boolean;
  singleMonitorFallback?: boolean;
  pattern?: TestPattern;
};
export type Monitor = { key: string; name: string; connector: string | null; width: number; height: number; aspect: string; operator: boolean };
export type OutputDisplays = { monitors: Monitor[]; shown: boolean; outputs: Record<string, OutputDisplay> };

export type Screens = ReturnType<typeof useScreens>;

export function useScreens(onError: (message: string) => void) {
  const [state, setState] = useState<OutputDisplays | null>(null);
  const load = useCallback(() => {
    void invoke<OutputDisplays>('get_output_displays').then(setState).catch(e => onError(String(e)));
  }, [onError]);

  useEffect(() => {
    let disposed = false;
    let cleanup: (() => void) | undefined;
    load();
    window.addEventListener('focus', load);
    void listen('output:displays-changed', () => { if (!disposed) load(); }).then(unlisten => {
      if (disposed) unlisten();
      else cleanup = unlisten;
    });
    return () => {
      disposed = true;
      cleanup?.();
      window.removeEventListener('focus', load);
    };
  }, [load]);

  const change = (output: Output, patch: Partial<OutputDisplay>) => {
    if (!state) return;
    const current = state.outputs[output];
    if (!current) return;
    const next = { ...current, ...patch };
    if (next.monitor == null) return;
    void invoke<OutputDisplays>('set_output_display', {
      output,
      key: state.monitors[next.monitor]?.key,
      monitor: next.monitor,
      fullscreen: next.fullscreen,
      size: next.size,
      aspect: next.aspect,
      geometry: next.geometry ?? null,
      decorations: next.decorations ?? false,
      allowOperatorFullscreen: next.allowOperatorFullscreen ?? false,
    })
      .then(setState)
      .catch(e => { onError(String(e)); load(); });
  };

  const show = (output: Output, shown: boolean) => {
    void invoke<OutputDisplays>('set_output_shown', { output, shown }).then(setState).catch(e => { onError(String(e)); load(); });
  };

  const setPattern = (output: Output, pattern: TestPattern) => {
    void invoke('set_output_pattern', { output, pattern }).then(() => load()).catch(e => onError(String(e)));
  };

  const identify = () => {
    void invoke('identify_outputs').catch(e => onError(String(e)));
  };

  return { state, change, show, setPattern, identify, reload: load };
}
