import { useEffect, useRef } from 'react';
import type { VerseStep } from '../api/models';
import { overlayOpen } from '../ui/overlayOpen';

type Shortcuts = {
  run: (work: () => Promise<unknown>) => Promise<void>;
  quickSearch: () => Promise<void>;
  bible: () => void;
  stepActiveBible?: (action: VerseStep) => Promise<void>;
};

export function useShortcuts({ run, quickSearch, bible, stepActiveBible }: Shortcuts) {
  const latest = useRef({ quickSearch, bible, stepActiveBible });
  useEffect(() => { latest.current = { quickSearch, bible, stepActiveBible }; });
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.defaultPrevented || overlayOpen()) return;
      if (!(event.ctrlKey || event.metaKey) || event.altKey) return;
      const key = event.key.toLowerCase();
      if (key === 'k') { event.preventDefault(); void run(() => latest.current.quickSearch()); }
      if (key === 'b') { event.preventDefault(); latest.current.bible(); }
      if (event.key === 'ArrowRight' && latest.current.stepActiveBible) {
        event.preventDefault();
        void run(() => latest.current.stepActiveBible!(event.shiftKey ? 'append_next' : 'next_verse'));
      }
      if (event.key === 'ArrowLeft' && latest.current.stepActiveBible) {
        event.preventDefault();
        void run(() => latest.current.stepActiveBible!(event.shiftKey ? 'shrink_end' : 'prev_verse'));
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [run]);
}
