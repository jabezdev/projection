import { useEffect, useRef, useState } from 'react';
import type { Theme } from '../../api/motion';
import { invoke, isTauri } from '../../api/tauri';
import { hash, sampleFields } from './sample';

const cache = new Map<string, string>();
let queue: Promise<unknown> = Promise.resolve();

async function render(theme: Theme, fields: Record<string, string>) {
  const template = theme.motion;
  if (!template) return '';
  return invoke<string>('preview_motion', { template, region: 'hold', localTime: 0, fields: sampleFields(fields) });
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
