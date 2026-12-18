import { useEffect, useRef } from 'react';
import { overlayOpen } from '../ui/overlayOpen';
import { columnIndex, focusColumn } from './focusColumn';

type Shortcuts = { run: (work: () => Promise<unknown>) => Promise<void>; quickSearch: () => Promise<void>; bible: () => void; help: () => void };

const editing = (target: EventTarget | null) => !!(target as HTMLElement | null)?.closest?.('input, textarea, select, [contenteditable=""], [contenteditable="true"]');

export function useShortcuts({ run, quickSearch, bible, help }: Shortcuts) {
  const latest = useRef({ quickSearch, bible, help });
  useEffect(() => { latest.current = { quickSearch, bible, help }; });
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.defaultPrevented || overlayOpen()) return;
      if (event.key === '?' && !event.ctrlKey && !event.altKey && !editing(event.target)) { event.preventDefault(); latest.current.help(); return; }
      if ((event.ctrlKey || event.metaKey) && event.key === '/') { event.preventDefault(); latest.current.help(); return; }
      if (!(event.ctrlKey || event.metaKey) || event.altKey) return;
      const key = event.key.toLowerCase();
      const column = columnIndex(key);
      if (column !== null) { event.preventDefault(); focusColumn(column); return; }
      if (key === 'k') { event.preventDefault(); void run(() => latest.current.quickSearch()); }
      if (key === 'b') { event.preventDefault(); latest.current.bible(); }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [run]);
}
