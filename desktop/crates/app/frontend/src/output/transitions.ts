import type { TransitionKind } from './outputState';

export const transitionKinds: [TransitionKind, string][] = [
  ['fade', 'Crossfade'], ['cut', 'Cut'], ['slide', 'Slide'], ['wipe', 'Wipe'], ['dip', 'Fade through black'], ['zoom', 'Zoom'], ['drift', 'Drift'],
];

export const usesDirection = (kind: TransitionKind) => kind === 'slide' || kind === 'wipe' || kind === 'drift';
