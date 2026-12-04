import { useState } from 'react';

export type LyricsView = { mode: 'stream' | 'grid'; columns: number };

const KEY = 'palto.lyricsView';
const DEFAULT: LyricsView = { mode: 'stream', columns: 3 };

function load(): LyricsView {
  try { return { ...DEFAULT, ...JSON.parse(localStorage.getItem(KEY) ?? '{}') as Partial<LyricsView> }; } catch { return DEFAULT; }
}

export function useLyricsView() {
  const [view, setView] = useState(load);
  const update = (change: Partial<LyricsView>) => setView(old => {
    const next = { ...old, ...change };
    try { localStorage.setItem(KEY, JSON.stringify(next)); } catch { return next; }
    return next;
  });
  return [view, update] as const;
}
