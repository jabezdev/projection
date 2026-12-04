import { useEffect } from 'react';
import { hideEmphasis } from '../../api/motionControl';

export function useMotionKeys(onError: (message: string) => void) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!e.altKey || e.ctrlKey || e.metaKey || e.repeat || e.code !== 'KeyO' || (e.target as HTMLElement | null)?.closest('input, textarea')) return;
      e.preventDefault();
      void hideEmphasis().catch((err: unknown) => onError(String(err)));
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onError]);
}
