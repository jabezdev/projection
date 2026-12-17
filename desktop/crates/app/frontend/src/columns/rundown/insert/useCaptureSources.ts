import { useEffect, useState } from 'react';
import { invoke, isTauri } from '../../../api/tauri';
import { listInputSources, setSendersEnabled } from '../../../api/liveSources';
import type { CaptureKind, CaptureSource } from '../../../api/models';
import { DEMO_SOURCES } from '../../../demo/service';
import { LIVE_KINDS } from '../../../library/liveSources';

type Method = { name: string; system_picker: boolean };
type State = { list: CaptureSource[]; live: CaptureSource[]; picker: boolean };

export function useCaptureSources(wanted: boolean) {
  const [state, setState] = useState<State>({ list: isTauri() ? [] : DEMO_SOURCES, live: [], picker: false });
  useEffect(() => {
    if (!wanted) return;
    let disposed = false;
    const patch = (change: Partial<State>) => { if (!disposed) setState(s => ({ ...s, ...change })); };
    void Promise.all(LIVE_KINDS.map(kind => listInputSources(kind).catch(() => [] as CaptureSource[]))).then(lists => patch({ live: lists.flat() }));
    if (!isTauri()) return () => { disposed = true; };
    void invoke<{ current: string | null; methods: Method[] }>('get_capture_methods').then(async methods => {
      const current = methods.methods.find(m => m.name === methods.current);
      if (!current) return;
      if (current.system_picker) return patch({ list: [], picker: true });
      patch({ list: await invoke<CaptureSource[]>('list_capture_sources'), picker: false });
    }).catch(() => {});
    return () => { disposed = true; };
  }, [wanted]);
  const choose = async (source: CaptureSource) => { if (source.kind !== 'phone') return source; await setSendersEnabled(true); return { ...source, name: source.name.replace(/ \(.*$/, '') }; };
  return { ...state, choose, pick: (kind: CaptureKind) => invoke<CaptureSource | null>('pick_capture_source', { kind }) };
}
