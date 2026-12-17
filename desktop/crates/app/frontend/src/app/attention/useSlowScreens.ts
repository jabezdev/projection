import { useEffect, useState } from 'react';
import { listen } from '../../api/tauri';

type Status = { slow: boolean; detail: string };

export function useSlowScreens(): [string | null, () => void] {
  const [detail, setDetail] = useState<string | null>(null);
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;
    void listen<Status>('system:performance', event => setDetail(event.payload.slow ? event.payload.detail : null)).then(u => { if (disposed) u(); else unlisten = u; });
    return () => { disposed = true; unlisten?.(); };
  }, []);
  return [detail, () => setDetail(null)];
}
