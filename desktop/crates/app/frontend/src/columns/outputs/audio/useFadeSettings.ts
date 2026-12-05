import { useState } from 'react';

export type FadeEnd = 'stop' | 'pause';
export type FadeSettings = { ms: number; then: FadeEnd };

const KEY = 'palto.music.fade';
const DEFAULT: FadeSettings = { ms: 2000, then: 'stop' };
export const FADE_LENGTHS = [1000, 2000, 3000, 5000, 8000, 12000];

const read = (): FadeSettings => {
  try {
    const value = JSON.parse(localStorage.getItem(KEY) ?? 'null') as Partial<FadeSettings> | null;
    return { ms: FADE_LENGTHS.includes(Number(value?.ms)) ? Number(value?.ms) : DEFAULT.ms, then: value?.then === 'pause' ? 'pause' : 'stop' };
  } catch { return DEFAULT; }
};

export function useFadeSettings() {
  const [settings, setSettings] = useState(read);
  const change = (patch: Partial<FadeSettings>) => setSettings(old => {
    const next = { ...old, ...patch };
    try { localStorage.setItem(KEY, JSON.stringify(next)); } catch { return next; }
    return next;
  });
  return [settings, change] as const;
}
