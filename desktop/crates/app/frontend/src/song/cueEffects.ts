import type { CueEffect, CueEffects } from '../api/models';

export type Phase = 'off' | 'in' | 'hold' | 'out';
export type Envelope = { opacity: number; scale: number; dx: number; dy: number };
export type EffectChoice = { kind: string; label: string };

export const effectChoices: Record<'in' | 'hold' | 'out', EffectChoice[]> = {
  in: [{ kind: '', label: 'Theme’s own' }, { kind: 'cut', label: 'Cut' }, { kind: 'fade', label: 'Fade' }, { kind: 'rise', label: 'Rise up' }, { kind: 'sweep', label: 'Sweep in' }, { kind: 'scale', label: 'Scale up' }, { kind: 'pop', label: 'Pop' }],
  hold: [{ kind: '', label: 'Theme’s own' }, { kind: 'pulse', label: 'Pulse' }, { kind: 'float', label: 'Float' }, { kind: 'breathe', label: 'Breathe' }],
  out: [{ kind: '', label: 'Theme’s own' }, { kind: 'cut', label: 'Cut' }, { kind: 'fade', label: 'Fade' }, { kind: 'drop', label: 'Drop' }, { kind: 'sweep', label: 'Sweep out' }, { kind: 'shrink', label: 'Shrink' }],
};

const STILL: Envelope = { opacity: 1, scale: 1, dx: 0, dy: 0 };
const ease = (t: number) => 1 - (1 - Math.min(1, Math.max(0, t))) ** 3;

export function envelope(effect: CueEffect, phase: Phase, local: number): Envelope {
  const secs = effect.ms / 1000;
  const t = secs <= 0 ? 1 : Math.min(1, Math.max(0, local / secs));
  const e = ease(t);
  const wave = (period: number) => Math.sin(local * Math.PI * 2 / period);
  const k = `${phase}:${effect.kind}`;
  switch (k) {
    case 'in:fade': return { ...STILL, opacity: e };
    case 'in:rise': return { ...STILL, opacity: e, dy: (1 - e) * 0.08 };
    case 'in:sweep': return { ...STILL, opacity: e, dx: (1 - e) * 0.15 };
    case 'in:scale': return { ...STILL, opacity: e, scale: 0.6 + 0.4 * e };
    case 'in:pop': return { ...STILL, opacity: e, scale: 1 + 0.18 * Math.sin(Math.PI * t) * (1 - t) - 0.3 * (1 - e) };
    case 'hold:pulse': return { ...STILL, scale: 1 + 0.035 * wave(1.2) };
    case 'hold:float': return { ...STILL, dy: 0.012 * wave(3) };
    case 'hold:breathe': return { ...STILL, opacity: 0.85 + 0.15 * wave(2.4) };
    case 'out:fade': return { ...STILL, opacity: 1 - e };
    case 'out:drop': return { ...STILL, opacity: 1 - e, dy: e * 0.1 };
    case 'out:sweep': return { ...STILL, opacity: 1 - e, dx: -e * 0.15 };
    case 'out:shrink': return { ...STILL, opacity: 1 - e, scale: 1 - 0.4 * e };
  }
  return phase === 'out' ? { ...STILL, opacity: t >= 1 ? 0 : 1 } : STILL;
}

export const chosen = (effects: CueEffects | undefined, phase: Phase) => phase === 'off' ? undefined : effects?.[phase];

export function cleanEffects(effects: CueEffects): CueEffects | undefined {
  const kept = Object.fromEntries(Object.entries(effects).filter(([, e]) => e && e.kind)) as CueEffects;
  return Object.keys(kept).length ? kept : undefined;
}
