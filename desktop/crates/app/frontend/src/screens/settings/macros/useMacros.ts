import { useCallback, useEffect, useState } from 'react';
import { invoke, isTauri } from '../../../api/tauri';
import type { Macro } from '../../../api/macros';

export type { Macro, MacroStep } from '../../../api/macros';

export function useMacros() {
  const [macros, setMacros] = useState<Macro[]>([]);
  const [error, setError] = useState('');
  useEffect(() => { if (isTauri()) void invoke<Macro[]>('get_macros').then(setMacros).catch(e => setError(String(e))); }, []);
  const save = useCallback(async (next: Macro[]) => {
    setError('');
    try { setMacros(await invoke<Macro[]>('save_macros', { macros: next })); return true; } catch (e) { setError(String(e)); return false; }
  }, []);
  return { macros, save, error };
}
