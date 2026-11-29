import { useEffect, useState } from 'react';
import { invoke, isTauri } from '../../../api/tauri';
import type { CaptureKind, CaptureSource } from '../../../api/models';
import { DEMO_SOURCES } from '../../../demo/service';

type Method = { name: string; system_picker: boolean };

export function useCaptureSources(wanted: boolean) {
  const [state, setState] = useState<{ list: CaptureSource[]; picker: boolean }>({ list: isTauri() ? [] : DEMO_SOURCES, picker: false });
  useEffect(() => {
    if (!wanted || !isTauri()) return;
    let disposed = false;
    void invoke<{ current: string | null; methods: Method[] }>('get_capture_methods').then(async methods => {
      const current = methods.methods.find(m => m.name === methods.current);
      if (!current) return;
      if (current.system_picker) { if (!disposed) setState({ list: [], picker: true }); return; }
      const list = await invoke<CaptureSource[]>('list_capture_sources');
      if (!disposed) setState({ list, picker: false });
    }).catch(() => {});
    return () => { disposed = true; };
  }, [wanted]);
  return { ...state, pick: (kind: CaptureKind) => invoke<CaptureSource | null>('pick_capture_source', { kind }) };
}
