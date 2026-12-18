export const ZOOM_STEPS = [80, 90, 100, 110, 125, 150, 175, 200] as const;
export type TouchMode = 'auto' | 'on' | 'off';
export type DisplayPrefs = { zoom: number; touch: TouchMode; reduceMotion: boolean; highContrast: boolean };

export const DEFAULT_PREFS: DisplayPrefs = { zoom: 100, touch: 'auto', reduceMotion: false, highContrast: false };
export const PREFS_KEY = 'palto.display';

const TOUCH_MODES: TouchMode[] = ['auto', 'on', 'off'];

export function nearestZoom(value: number): number {
  if (!Number.isFinite(value)) return DEFAULT_PREFS.zoom;
  return ZOOM_STEPS.reduce((best, step) => Math.abs(step - value) < Math.abs(best - value) ? step : best);
}

export function stepZoom(current: number, direction: 1 | -1 | 0): number {
  if (direction === 0) return DEFAULT_PREFS.zoom;
  const index = ZOOM_STEPS.indexOf(nearestZoom(current) as (typeof ZOOM_STEPS)[number]);
  return ZOOM_STEPS[Math.max(0, Math.min(ZOOM_STEPS.length - 1, index + direction))];
}

export function normalizePrefs(raw: unknown): DisplayPrefs {
  const value = (raw && typeof raw === 'object' ? raw : {}) as Record<string, unknown>;
  return {
    zoom: typeof value.zoom === 'number' ? nearestZoom(value.zoom) : DEFAULT_PREFS.zoom,
    touch: TOUCH_MODES.includes(value.touch as TouchMode) ? value.touch as TouchMode : DEFAULT_PREFS.touch,
    reduceMotion: value.reduceMotion === true,
    highContrast: value.highContrast === true,
  };
}

export function touchActive(mode: TouchMode, coarsePointer: boolean): boolean {
  return mode === 'on' || (mode === 'auto' && coarsePointer);
}

export function readPrefs(): DisplayPrefs {
  try { return normalizePrefs(JSON.parse(localStorage.getItem(PREFS_KEY) ?? 'null')); } catch { return DEFAULT_PREFS; }
}

export function writePrefs(prefs: DisplayPrefs) {
  try { localStorage.setItem(PREFS_KEY, JSON.stringify(prefs)); } catch { return; }
}

export function zoomDirection(event: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'altKey'>): 1 | -1 | 0 | null {
  if (!(event.ctrlKey || event.metaKey) || event.altKey) return null;
  if (event.key === '+' || event.key === '=') return 1;
  if (event.key === '-' || event.key === '_') return -1;
  if (event.key === '0') return 0;
  return null;
}
