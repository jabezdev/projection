import { useEffect, useRef } from 'react';
import { overlayOpen } from '../ui/overlayOpen';

type Shortcuts = { run: (work: () => Promise<unknown>) => Promise<void>; quickSearch: () => Promise<void>; bible: () => void; assistant: () => void };

export function useShortcuts({ run, quickSearch, bible, assistant }: Shortcuts) {
  const latest = useRef({ quickSearch, bible, assistant });
  useEffect(() => { latest.current = { quickSearch, bible, assistant }; });
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.defaultPrevented || overlayOpen()) return;
      if (!(event.ctrlKey || event.metaKey) || event.altKey) return;
      const key = event.key.toLowerCase();
      if (key === 'k') { event.preventDefault(); void run(() => latest.current.quickSearch()); }
      if (key === 'b') { event.preventDefault(); latest.current.bible(); }
      if (key === 'j') { event.preventDefault(); latest.current.assistant(); }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [run]);
}
