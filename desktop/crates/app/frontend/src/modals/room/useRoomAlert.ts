import { useEffect, useRef, useState } from 'react';
import type { RoomSummary } from '../../api/room';
import { chime } from './chime';

export type RoomAlert = { title: string; detail: string };

export function useRoomAlert(summary: RoomSummary, open: boolean): [RoomAlert | null, () => void] {
  const [dismissed, setDismissed] = useState(0);
  const before = useRef(0);
  useEffect(() => {
    if (summary.unread > before.current && !open) chime();
    before.current = summary.unread;
  }, [summary.unread, open]);
  const shown = !open && summary.last_id > dismissed && summary.last_message;
  return [shown ? { title: `${shown[0] || 'A phone'} wrote to you`, detail: shown[1] } : null, () => setDismissed(summary.last_id)];
}
