import { useCallback, useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';
import type { GearAction, GearConfig, GearStatus } from './gearTypes';

export type Gear = {
  saved: GearConfig | null;
  draft: GearConfig | null;
  status: GearStatus | null;
  error: string;
  dirty: boolean;
  edit: (change: (config: GearConfig) => GearConfig) => void;
  save: () => Promise<void>;
  revert: () => void;
  run: (action: GearAction) => void;
};

export function useGear(): Gear {
  const [saved, setSaved] = useState<GearConfig | null>(null);
  const [draft, setDraft] = useState<GearConfig | null>(null);
  const [status, setStatus] = useState<GearStatus | null>(null);
  const [error, setError] = useState('');
  useEffect(() => {
    void invoke<GearConfig>('get_gear_config').then(config => { setSaved(config); setDraft(config); }, e => setError(String(e)));
    const load = () => void invoke<GearStatus>('get_gear_status').then(setStatus, () => {});
    load();
    const timer = window.setInterval(load, 1000);
    return () => window.clearInterval(timer);
  }, []);
  const edit = useCallback((change: (config: GearConfig) => GearConfig) => setDraft(current => (current ? change(current) : current)), []);
  const save = useCallback(async () => {
    if (!draft) return;
    setError('');
    try { await invoke('set_gear_config', { config: draft }); setSaved(draft); } catch (e) { setError(String(e)); }
  }, [draft]);
  const revert = useCallback(() => { setDraft(saved); setError(''); }, [saved]);
  const run = useCallback((action: GearAction) => void invoke('gear_do', { action }).catch(e => setError(String(e))), []);
  return { saved, draft, status, error, dirty: JSON.stringify(saved) !== JSON.stringify(draft), edit, save, revert, run };
}
