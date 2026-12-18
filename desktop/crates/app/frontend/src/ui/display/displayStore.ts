import { useSyncExternalStore } from 'react';
import { isTauri } from '../../api/tauri';
import { readPrefs, touchActive, writePrefs, type DisplayPrefs } from './displayPrefs';

let prefs = readPrefs();
const listeners = new Set<() => void>();
const pointer = typeof matchMedia === 'function' ? matchMedia('(pointer: coarse)') : null;

async function applyZoom(percent: number) {
  if (!isTauri()) { document.documentElement.style.zoom = percent === 100 ? '' : String(percent / 100); return; }
  try {
    const { getCurrentWebview } = await import('@tauri-apps/api/webview');
    await getCurrentWebview().setZoom(percent / 100);
  } catch (error) { console.error(error); }
}

export function applyDisplay() {
  const root = document.documentElement;
  root.toggleAttribute('data-touch', touchActive(prefs.touch, pointer?.matches ?? false));
  root.toggleAttribute('data-reduce-motion', prefs.reduceMotion);
  root.toggleAttribute('data-high-contrast', prefs.highContrast);
  void applyZoom(prefs.zoom);
}

export function setDisplayPrefs(change: Partial<DisplayPrefs>) {
  prefs = { ...prefs, ...change };
  writePrefs(prefs);
  applyDisplay();
  listeners.forEach(listener => listener());
}

export function startDisplay() {
  applyDisplay();
  pointer?.addEventListener('change', applyDisplay);
}

export const getDisplayPrefs = () => prefs;

export function useDisplayPrefs(): DisplayPrefs {
  return useSyncExternalStore(listener => { listeners.add(listener); return () => { listeners.delete(listener); }; }, getDisplayPrefs);
}
