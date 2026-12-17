import { useEffect } from 'react';
import { invoke, isTauri, listen } from '../api/tauri';

export function useQuitGuard(confirm: (message: string, action: string) => Promise<boolean>, onError: (message: string) => void) {
  useEffect(() => {
    if (!isTauri()) return;
    let disposed = false;
    let stop: (() => void) | undefined;
    void listen('app:quit-requested', () => {
      void confirm('The screens are showing. Quitting closes them and ends whatever is on air. Quit PALTO?', 'Quit PALTO')
        .then(ok => ok && invoke('quit_app'))
        .catch(e => onError(String(e)));
    }).then(unlisten => { if (disposed) unlisten(); else stop = unlisten; });
    return () => { disposed = true; stop?.(); };
  }, [confirm, onError]);
}
