import { useEffect, useState } from 'react';
import { invoke, isTauri } from '../../../api/tauri';
import { rangeMs, type Range } from './usageRange';

export type UsageSong = { songId: string; title: string; ccli: string | null; count: number; lastMs: number };
export type UsageReport = { services: number; songs: UsageSong[] };

export function useUsageReport(range: Range) {
  const [report, setReport] = useState<UsageReport | null>(null);
  const [error, setError] = useState('');
  const [revision, setRevision] = useState(0);
  const bounds = rangeMs(range);
  const from = bounds?.[0];
  const to = bounds?.[1];
  useEffect(() => {
    if (!isTauri() || from === undefined || to === undefined) return;
    let current = true;
    void invoke<UsageReport>('song_usage_report', { fromMs: from, toMs: to }).then(
      next => { if (current) { setReport(next); setError(''); } },
      e => { if (current) setError(String(e)); },
    );
    return () => { current = false; };
  }, [from, to, revision]);
  return { report: bounds ? report : null, error, setError, reload: () => setRevision(r => r + 1), bounds };
}
