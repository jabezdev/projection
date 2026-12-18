import { useEffect, useState } from 'react';
import { invoke, isTauri, listen } from '../api/tauri';

export type TransitionKind = 'fade' | 'cut' | 'slide';
export type Easing = 'linear' | 'ease' | 'ease_in' | 'ease_out' | 'ease_in_out';
export type TransitionDirection = 'left' | 'right' | 'up' | 'down';
export type VerseNumberStyle = 'hidden' | 'inline' | 'superscript' | 'bracketed';
export type ReferencePosition = 'bottom' | 'top' | 'hidden';
export type Look = { id: string; name: string; changes: Record<string, string> };
export type OutputConfig = {
  version?: number;
  font: string; size: number; weight: number; italic: boolean; caps: boolean;
  color: string; align: 'left' | 'center' | 'right'; vertical: 'top' | 'center' | 'bottom';
  marginX: number; marginY: number; lineHeight: number; letterSpacing: number;
  border: number; borderColor: string; boxColor: string; boxOpacity: number;
  backgroundFit: 'cover' | 'contain'; transition: number;
  transitionKind: TransitionKind; transitionEasing: Easing; transitionDirection: TransitionDirection;
  textShadow: boolean; shadowSize: number; shadowOffsetX: number; shadowOffsetY: number; shadowColor: string; shadowOpacity: number;
  textOutline: boolean; outlineWidth: number; outlineColor: string;
  textGlow: boolean; glowSize: number; glowColor: string; glowOpacity: number;
  shaderColorA: string; shaderColorB: string; shaderSpeed: number; shaderAnimate: boolean;
  confidenceSize: number; confidenceFont: string; confidenceLineHeight: number; confidenceWeight: number; confidenceCaps: boolean;
  confidenceFocus: number; confidenceTitles: boolean;
  confidenceClock: boolean; confidenceClock24h: boolean; confidenceTape: boolean; confidenceTimerWarn: number; confidenceTransition: number;
  logoPath: string;
  verseNumbers: VerseNumberStyle;
  verseNumberColor: string;
  redLetter: boolean;
  redLetterColor: string;
  referencePosition: ReferencePosition;
  showTranslationName: boolean;
  versesPerSlide: number;
  bibleLooks: Look[];
  looks: Look[];
  defaultLook: string;
};
export const defaultOutputConfig: OutputConfig = {
  font: 'Geist', size: 6, weight: 800, italic: false, caps: false, color: '#ffffff', align: 'center', vertical: 'bottom',
  marginX: 5, marginY: 10, lineHeight: 1.2, letterSpacing: 0, border: 0, borderColor: '#ffffff', boxColor: '#000000', boxOpacity: 0,
  backgroundFit: 'cover', transition: 250, transitionKind: 'fade', transitionEasing: 'linear', transitionDirection: 'left',
  textShadow: false, shadowSize: 8, shadowOffsetX: 0, shadowOffsetY: 4, shadowColor: '#000000', shadowOpacity: 80,
  textOutline: false, outlineWidth: 3, outlineColor: '#000000',
  textGlow: false, glowSize: 12, glowColor: '#ffffff', glowOpacity: 60,
  shaderColorA: '#14213d', shaderColorB: '#47c6bd', shaderSpeed: 1, shaderAnimate: true,
  confidenceSize: 4, confidenceFont: 'Geist', confidenceLineHeight: 1.35, confidenceWeight: 600, confidenceCaps: false,
  confidenceFocus: 35, confidenceTitles: true,
  confidenceClock: true, confidenceClock24h: true, confidenceTape: true, confidenceTimerWarn: 2, confidenceTransition: 250,
  logoPath: '',
  verseNumbers: 'hidden',
  verseNumberColor: '',
  redLetter: true,
  redLetterColor: '#e05252',
  referencePosition: 'bottom',
  showTranslationName: true,
  versesPerSlide: 1,
  bibleLooks: [
    { id: 'bible-lower-third', name: 'Lower third', changes: { vertical: 'bottom', align: 'left', size: '3.6', weight: '600', marginX: '6', marginY: '6', lineHeight: '1.3', boxColor: '#000000', boxOpacity: '70' } },
    { id: 'bible-big-centered', name: 'Big centered', changes: { vertical: 'center', size: '6.5', lineHeight: '1.15', textShadow: 'true', shadowSize: '16', shadowOpacity: '85' } },
    { id: 'bible-clean-white', name: 'Clean white', changes: { vertical: 'center', size: '4.6', weight: '600', color: '#111111', boxColor: '#ffffff', boxOpacity: '92', lineHeight: '1.3' } },
    { id: 'bible-reading', name: 'Reading', changes: { vertical: 'center', align: 'left', size: '4.2', weight: '500', marginX: '10', lineHeight: '1.45', verseNumbers: 'superscript', redLetter: 'true' } },
  ],
  looks: [
    { id: 'standard', name: 'Standard', changes: {} },
    { id: 'bold-caps', name: 'Bold caps', changes: { weight: '900', caps: 'true', size: '6.5', letterSpacing: '1' } },
    { id: 'lower-third', name: 'Lower third', changes: { vertical: 'bottom', align: 'left', size: '4.2', marginY: '6', boxOpacity: '70', boxColor: '#000000' } },
    { id: 'soft-shadow', name: 'Soft shadow', changes: { weight: '600', textShadow: 'true', shadowSize: '18', shadowOpacity: '90' } },
    { id: 'hymn', name: 'Hymn', changes: { font: 'Georgia', weight: '400', lineHeight: '1.35', vertical: 'center' } },
    { id: 'outlined', name: 'Outlined', changes: { textOutline: 'true', outlineWidth: '4', caps: 'true' } },
  ],
  defaultLook: 'standard',
};
export const shaderPresets = [{ name: 'gradient', title: 'Gradient (animated)' }, { name: 'aurora', title: 'Aurora (animated)' }, { name: 'bokeh', title: 'Bokeh lights (animated)' }] as const;
const prefix = 'magi.output.';
export function useOutputState<T extends object>(domain: 'config', defaults: T): [T, (value: T) => Promise<void>] {
  const [value, setValue] = useState<T>(() => {
    try { return { ...defaults, ...JSON.parse(localStorage.getItem(prefix + domain) || '{}') }; } catch { return defaults; }
  });
  useEffect(() => {
    let disposed = false;
    let cleanup: (() => void) | undefined;
    if (isTauri()) {
      void (async () => {
        const unlisten = await listen<{ domain: string; value: T }>('output:changed', ({ payload }) => { if (!disposed && payload.domain === domain) setValue({ ...defaults, ...payload.value }); });
        if (disposed) { unlisten(); return; }
        cleanup = unlisten;
        const saved = await invoke<T>('get_output_state', { domain });
        if (!disposed) setValue({ ...defaults, ...saved });
      })().catch(console.error);
    }
    const receive = (event: StorageEvent) => { if (event.key === prefix + domain && event.newValue) { try { setValue({ ...defaults, ...JSON.parse(event.newValue) }); } catch {  } } };
    window.addEventListener('storage', receive);
    return () => { disposed = true; cleanup?.(); window.removeEventListener('storage', receive); };
  }, [domain, defaults]);
  async function update(next: T) {
    setValue(next);
    if (isTauri()) await invoke('set_output_state', { domain, value: next });
    else localStorage.setItem(prefix + domain, JSON.stringify(next));
  }
  return [value, update];
}
