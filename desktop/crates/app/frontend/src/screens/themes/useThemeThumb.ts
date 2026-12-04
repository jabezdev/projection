import { useEffect, useRef, useState } from 'react';
import type { Theme } from '../../api/motion';
import { invoke, isTauri } from '../../api/tauri';

const SAMPLE = { line: 'Amazing grace, how sweet the sound', title: 'Amazing Grace', name: 'Jane Doe', ref: 'John 3:16', verse: 'For God so loved the world' };
const cache = new Map<string, string>();
let queue: Promise<unknown> = Promise.resolve();

function hash(text: string) {
  let h = 5381;
  for (let i = 0; i < text.length; i++) h = (h * 33 + text.charCodeAt(i)) | 0;
  return (h >>> 0).toString(36);
}

async function render(theme: Theme) {
  const template = theme.motion;
  if (!template) return '';
  const data = await invoke<ArrayBuffer | Uint8Array | number[]>('preview_motion', { template, region: 'hold', localTime: template.durationIn + 0.5, fields: SAMPLE });
  const bytes = data instanceof ArrayBuffer ? new Uint8Array(data) : Uint8Array.from(data as ArrayLike<number>);
  return URL.createObjectURL(new Blob([bytes.buffer as ArrayBuffer], { type: 'image/png' }));
}

export function useThemeThumb(theme: Theme | null) {
  const key = theme && isTauri() && theme.motion ? `${theme.id}:${hash(JSON.stringify(theme.motion))}` : '';
  const [made, setMade] = useState<{ key: string; url: string } | null>(null);
  const latest = useRef(theme);
  useEffect(() => { latest.current = theme; });
  useEffect(() => {
    if (!key || cache.has(key)) return;
    let alive = true;
    queue = queue.then(async () => {
      const source = latest.current;
      if (!alive || !source) return;
      const url = cache.get(key) ?? await render(source).catch(() => '');
      if (url) cache.set(key, url);
      if (alive) setMade({ key, url });
    });
    return () => { alive = false; };
  }, [key]);
  return cache.get(key) ?? (made?.key === key ? made.url : '');
}
