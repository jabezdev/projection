import { useCallback, useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';
import CongregationSettings from './CongregationSettings';
import FollowSettings from './FollowSettings';
import GuestLinks from './GuestLinks';
import type { RoomSettingsView, Run } from './types';

export default function RoomSettings({ onError }: { onError: (message: string) => void }) {
  const [room, setRoom] = useState<RoomSettingsView | null>(null);
  const load = useCallback(() => invoke<RoomSettingsView | undefined>('get_room_settings').then(view => { if (view) setRoom(view); }), []);
  useEffect(() => {
    void load().catch(() => {});
    const timer = window.setInterval(() => void load().catch(() => {}), 1000);
    return () => window.clearInterval(timer);
  }, [load]);
  const run: Run = useCallback(async (command, args) => {
    try { await invoke(command, args); await load(); } catch (e) { onError(String(e)); }
  }, [load, onError]);
  if (!room) return null;
  return <>
    <CongregationSettings room={room} run={run}/>
    <GuestLinks room={room} run={run}/>
    <FollowSettings room={room} run={run}/>
  </>;
}
