import { useEffect, useState } from 'react';
import { listen } from '../../api/tauri';
import type { UpdateState } from '../../screens/settings/system/UpdateSettings';

export function useUpdateReady(): [string | null, () => void] {
  const [version, setVersion] = useState<string | null>(null);
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void listen<UpdateState>('update:state', event => { if (event.payload.state === 'ready') setVersion(event.payload.version); }).then(u => { unlisten = u; });
    return () => unlisten?.();
  }, []);
  return [version, () => setVersion(null)];
}
