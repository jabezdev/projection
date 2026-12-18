import { useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';

export type FeedStatus = {
  id: string;
  ndi?: { receivers: number; error?: string | null } | null;
  recording?: { path: string; seconds: number; frames: number; error?: string | null } | null;
  viewers: number;
};

export function useFeedStatus(): { statuses: Record<string, FeedStatus>; reload: () => void } {
  const [statuses, setStatuses] = useState<Record<string, FeedStatus>>({});
  const [tick, setTick] = useState(0);
  useEffect(() => {
    let disposed = false;
    const load = () => void invoke<FeedStatus[]>('get_feed_status')
      .then(list => { if (!disposed) setStatuses(Object.fromEntries((list ?? []).map(s => [s.id, s]))); })
      .catch(() => {});
    load();
    const timer = window.setInterval(load, 1000);
    return () => { disposed = true; window.clearInterval(timer); };
  }, [tick]);
  return { statuses, reload: () => setTick(n => n + 1) };
}

export function clock(seconds: number): string {
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${pad(Math.floor(seconds / 3600))}:${pad(Math.floor(seconds / 60) % 60)}:${pad(seconds % 60)}`;
}
