import { useEffect, useRef } from 'react';
import { overlayOpen } from '../ui/overlayOpen';

type Shortcuts = { run: (work: () => Promise<unknown>) => Promise<void>; quickSearch: () => Promise<void>; bible: () => void; quickText: () => void };

export function useShortcuts({ run, quickSearch, bible, quickText }: Shortcuts) {
  const latest = useRef({ quickSearch, bible, quickText });
  useEffect(() => { latest.current = { quickSearch, bible, quickText }; });
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.defaultPrevented || overlayOpen()) return;
      if (!(event.ctrlKey || event.metaKey) || event.altKey) return;
      const key = event.key.toLowerCase();
      if (key === 'k') { event.preventDefault(); void run(() => latest.current.quickSearch()); }
      if (key === 'b') { event.preventDefault(); latest.current.bible(); }
      if (key === 't') { event.preventDefault(); latest.current.quickText(); }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [run]);
}
