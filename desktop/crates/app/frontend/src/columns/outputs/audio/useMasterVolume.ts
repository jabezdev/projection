import { useEffect, useRef, useState } from 'react';
import { invoke, isTauri } from '../../../api/tauri';

const EVERY_MS = 80;

export function useMasterVolume(onError: (message: string) => void) {
  const [volume, setVolume] = useState(100);
  const pending = useRef<number | null>(null);
  const timer = useRef<number | undefined>(undefined);
  useEffect(() => {
    if (isTauri()) void invoke<number>('get_master_volume').then(setVolume).catch(() => {});
    return () => window.clearTimeout(timer.current);
  }, []);
  const flush = () => {
    timer.current = undefined;
    const value = pending.current;
    pending.current = null;
    if (value !== null) void invoke('set_master_volume', { volume: value }).catch(e => onError(String(e)));
  };
  const change = (value: number) => {
    setVolume(value);
    pending.current = value;
    if (timer.current === undefined) timer.current = window.setTimeout(flush, EVERY_MS);
  };
  return [volume, change] as const;
}
