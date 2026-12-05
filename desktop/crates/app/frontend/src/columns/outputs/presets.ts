import type { Cleared, DisplayMode } from '../../api/useEngine';

export const NOTHING_CLEARED: Cleared = { background: false, slide: false, audio: false, messages: false, graphics: false };

export function presets(cleared: Cleared, display: DisplayMode) {
  const text = cleared.slide || display === 'clear';
  const black = display === 'black' || (cleared.background && text && cleared.graphics);
  return { black, clear: !black && !cleared.background && text && cleared.graphics };
}
