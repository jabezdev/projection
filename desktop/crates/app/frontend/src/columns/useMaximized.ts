import { useEffect, useState } from 'react';
import { isTauri } from '../api/tauri';

export function useMaximized(): boolean | null {
  const [maximized, setMaximized] = useState<boolean | null>(null);
  useEffect(() => {
    let disposed = false;
    let cleanup: (() => void) | undefined;
    if (isTauri()) {
      void import('@tauri-apps/api/window').then(async ({ getCurrentWindow }) => {
        const window = getCurrentWindow();
        const check = async () => {
          const value = (await window.isMaximized()) || (await window.isFullscreen());
          if (!disposed) setMaximized(value);
        };
        await check();
        const unlisten = await window.onResized(() => void check());
        if (disposed) unlisten(); else cleanup = unlisten;
      }).catch(() => { if (!disposed) setMaximized(false); });
    } else {
      const check = () => setMaximized(Boolean(document.fullscreenElement)
        || (window.outerWidth >= screen.availWidth - 2 && window.outerHeight >= screen.availHeight - 2));
      check();
      window.addEventListener('resize', check);
      cleanup = () => window.removeEventListener('resize', check);
    }
    return () => { disposed = true; cleanup?.(); };
  }, []);
  return maximized;
}
