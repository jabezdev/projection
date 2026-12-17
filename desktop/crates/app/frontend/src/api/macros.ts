import type { Action } from './input';

export type MacroStep = { step: 'do'; action: Action } | { step: 'wait'; ms: number };
export type Macro = { id: string; name: string; on_start: boolean; steps: MacroStep[] };
