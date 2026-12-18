import { useEffect } from 'react';
import { invoke } from '../../api/tauri';

export function useFirstRun(open: () => void) {
  useEffect(() => {
    let disposed = false;
    void (async () => {
      const done = await invoke<boolean>('get_setup_done');
      const notices = await invoke<unknown[] | undefined>('get_startup_warnings');
      if (!disposed && !done && !notices?.length) open();
    })().catch(() => {});
    return () => { disposed = true; };
  }, [open]);
}
