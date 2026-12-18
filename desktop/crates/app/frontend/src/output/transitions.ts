import type { TextIn, TransitionKind } from './outputState';

export const transitionKinds: [TransitionKind, string][] = [
  ['fade', 'Crossfade'], ['cut', 'Cut'], ['slide', 'Slide'], ['wipe', 'Wipe'], ['dip', 'Fade through black'], ['zoom', 'Zoom'], ['drift', 'Drift'],
];

export const usesDirection = (kind: TransitionKind) => kind === 'slide' || kind === 'wipe' || kind === 'drift';

export const textIns: [TextIn, string][] = [
  ['off', 'Off'], ['words', 'Words fade in'], ['rise', 'Words rise'], ['lines', 'Line by line'], ['type', 'Type on'], ['cascade', 'Letter cascade'],
];
