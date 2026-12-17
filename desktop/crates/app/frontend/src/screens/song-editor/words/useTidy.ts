import { useState } from 'react';
import { defaultTidy, type Tidy } from '../../../song/capitalize';

export type TidyOptions = Tidy & { onPaste: boolean };

const KEY = 'palto.tidy';
const DEFAULT: TidyOptions = { ...defaultTidy, onPaste: false };

function load(): TidyOptions {
  try { return { ...DEFAULT, ...JSON.parse(localStorage.getItem(KEY) ?? '{}') as Partial<TidyOptions> }; } catch { return DEFAULT; }
}

export function useTidy() {
  const [options, setOptions] = useState(load);
  const update = (change: Partial<TidyOptions>) => setOptions(old => {
    const next = { ...old, ...change };
    try { localStorage.setItem(KEY, JSON.stringify(next)); } catch { return next; }
    return next;
  });
  return [options, update] as const;
}
