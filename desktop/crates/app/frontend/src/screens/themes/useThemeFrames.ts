import { useEffect, useRef, useState } from 'react';
import type { MotionTemplate, Theme } from '../../api/motion';
import { invoke, isTauri } from '../../api/tauri';
import { hash, sampleFields } from './sample';

export type Frames = { frames: string[]; hold: number; fps: number };

const HOLD_MS = 1400;
const GAP_MS = 500;
const cache = new Map<string, Promise<Frames>>();

export function load(key: string, template: MotionTemplate, fields: Record<string, string>) {
  let made = cache.get(key);
  if (!made) {
    made = invoke<Frames>('preview_motion_frames', { template, fields: sampleFields(fields) });
    made.catch(() => cache.delete(key));
    cache.set(key, made);
  }
  return made;
}

export function useThemeFrames(theme: Theme | null, fields: Record<string, string> = {}, playing = false) {
  const key = playing && theme?.motion && isTauri() ? `${theme.id}:${hash(JSON.stringify([theme.motion, fields]))}` : '';
  const latest = useRef({ theme, fields });
  useEffect(() => { latest.current = { theme, fields }; });
  const [shown, setShown] = useState<{ key: string; url: string } | null>(null);
  useEffect(() => {
    const template = latest.current.theme?.motion;
    if (!key || !template) return;
    let alive = true;
    let timer = 0;
    load(key, template, latest.current.fields).then(({ frames, hold, fps }) => {
      if (!alive || !frames.length) return;
      let index = 0;
      const step = () => {
        setShown({ key, url: frames[index] });
        const wait = index === hold ? HOLD_MS : index === frames.length - 1 ? GAP_MS : 1000 / fps;
        index = (index + 1) % frames.length;
        timer = window.setTimeout(step, wait);
      };
      step();
    }).catch(() => {});
    return () => { alive = false; window.clearTimeout(timer); };
  }, [key]);
  return shown?.key === key ? shown.url : '';
}
