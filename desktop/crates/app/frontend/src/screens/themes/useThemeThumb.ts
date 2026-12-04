import { useEffect, useRef, useState } from 'react';
import type { Theme } from '../../api/motion';
import { invoke, isTauri } from '../../api/tauri';

const SAMPLE: Record<string, string> = { line: 'HOLY', text: 'HOLY', title: 'Amazing Grace', name: 'Jane Doe', ref: 'Revelation 4:8', verse: 'For God so loved the world' };
const cache = new Map<string, string>();
let queue: Promise<unknown> = Promise.resolve();

function hash(text: string) {
  let h = 5381;
  for (let i = 0; i < text.length; i++) h = (h * 33 + text.charCodeAt(i)) | 0;
  return (h >>> 0).toString(36);
}

async function render(theme: Theme, fields: Record<string, string>) {
  const template = theme.motion;
  if (!template) return '';
  const data = await invoke<ArrayBuffer | Uint8Array | number[]>('preview_motion', { template, region: 'hold', localTime: template.durationIn + 0.5, fields: { ...SAMPLE, ...Object.fromEntries(Object.entries(fields).filter(([, v]) => v.trim())) } });
  const bytes = data instanceof ArrayBuffer ? new Uint8Array(data) : Uint8Array.from(data as ArrayLike<number>);
  return URL.createObjectURL(new Blob([bytes.buffer as ArrayBuffer], { type: 'image/png' }));
}

export function useThemeThumb(theme: Theme | null, fields: Record<string, string> = {}) {
  const key = theme && isTauri() && theme.motion ? `${theme.id}:${hash(JSON.stringify([theme.motion, fields]))}` : '';
  const latestFields = useRef(fields);
  useEffect(() => { latestFields.current = fields; });
  const [made, setMade] = useState<{ key: string; url: string } | null>(null);
  const latest = useRef(theme);
  useEffect(() => { latest.current = theme; });
  useEffect(() => {
    if (!key || cache.has(key)) return;
    let alive = true;
    queue = queue.then(async () => {
      const source = latest.current;
      if (!alive || !source) return;
      const url = cache.get(key) ?? await render(source, latestFields.current).catch(() => '');
      if (url) cache.set(key, url);
      if (alive) setMade({ key, url });
    });
    return () => { alive = false; };
  }, [key]);
  return cache.get(key) ?? (made?.key === key ? made.url : '');
}
