import { useEffect } from 'react';
import { motionNext, motionOut, motionPlay } from '../../api/motionControl';

export function useMotionKeys(onError: (message: string) => void) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!e.altKey || e.ctrlKey || e.metaKey || e.repeat || (e.target as HTMLElement | null)?.closest('input, textarea')) return;
      const action = { KeyP: motionPlay, KeyN: motionNext, KeyO: motionOut }[e.code];
      if (!action) return;
      e.preventDefault();
      void action().catch(err => onError(String(err)));
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onError]);
}
