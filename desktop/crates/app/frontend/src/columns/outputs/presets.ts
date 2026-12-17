import type { Cleared, DisplayMode } from '../../api/useEngine';

export const NOTHING_CLEARED: Cleared = { background: false, slide: false, audio: false, messages: false, graphics: false, lower_third: false, overlays: false };

export function presets(cleared: Cleared, display: DisplayMode) {
  const text = cleared.slide || display === 'clear';
  const extras = cleared.graphics && cleared.lower_third && cleared.overlays;
  const black = display === 'black' || (cleared.background && text && extras);
  return { black, clear: !black && !cleared.background && text && extras };
}
