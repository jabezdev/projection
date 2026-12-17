import { useEffect, useState } from 'react';
import { listInputSources } from '../../../../api/liveSources';
import type { CaptureKind, CaptureSource } from '../../../../api/models';

export function useSources(kind: CaptureKind) {
  const [sources, setSources] = useState<CaptureSource[]>([]);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(true);
  const [round, setRound] = useState(0);
  useEffect(() => {
    let alive = true;
    void listInputSources(kind)
      .then(list => { if (alive) { setSources(list); setError(''); } })
      .catch(e => { if (alive) { setSources([]); setError(String(e)); } })
      .finally(() => { if (alive) setBusy(false); });
    return () => { alive = false; };
  }, [kind, round]);
  const refresh = () => { setBusy(true); setRound(r => r + 1); };
  return { sources, error, busy, refresh };
}
