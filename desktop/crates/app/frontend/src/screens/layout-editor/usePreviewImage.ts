import { useEffect, useRef, useState } from 'react';
import { previewLayout, type Layout } from '../../api/layout';
import { isTauri } from '../../api/tauri';

const DELAY_MS = 180;

export function usePreviewImage(layout: Layout) {
  const [url, setUrl] = useState('');
  const key = JSON.stringify(layout);
  const latest = useRef(layout);
  useEffect(() => { latest.current = layout; });
  useEffect(() => {
    if (!isTauri()) return;
    let alive = true;
    const timer = window.setTimeout(() => {
      previewLayout(latest.current).then(next => { if (alive && next) setUrl(next); }, () => {});
    }, DELAY_MS);
    return () => { alive = false; window.clearTimeout(timer); };
  }, [key]);
  return url;
}
