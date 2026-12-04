import { useEffect, useRef, useState } from 'react';
import { invoke } from '../../api/tauri';
import type { MotionTemplate, Region } from '../../api/motion';

export function usePreview(template: MotionTemplate, region: Region, localTime: number, fields: Record<string, string>) {
  const [url, setUrl] = useState('');
  const latest = useRef({ template, region, localTime, fields });
  useEffect(() => { latest.current = { template, region, localTime, fields }; });
  const busy = useRef(false);
  const dirty = useRef(false);
  const alive = useRef(true);

  async function pump() {
    if (busy.current) { dirty.current = true; return; }
    busy.current = true;
    do {
      dirty.current = false;
      const { template: t, region: r, localTime: lt, fields: f } = latest.current;
      try {
        const data = await invoke<ArrayBuffer | Uint8Array | number[]>('preview_motion', { template: t, region: r, localTime: lt, fields: f });
        if (!alive.current) return;
        const bytes = data instanceof ArrayBuffer ? new Uint8Array(data) : Uint8Array.from(data as ArrayLike<number>);
        const next = URL.createObjectURL(new Blob([bytes.buffer as ArrayBuffer], { type: 'image/png' }));
        setUrl(old => { if (old) URL.revokeObjectURL(old); return next; });
      } catch {}
    } while (dirty.current);
    busy.current = false;
  }

  useEffect(() => { pump(); }, [template, region, localTime, fields]);
  useEffect(() => { alive.current = true; return () => { alive.current = false; }; }, []);
  return url;
}
