import type { Color, Ease, Keyframe, Layer, MotionTemplate, Prop } from '../../../api/motion';

export type Value = number | number[];

export function getPath(obj: unknown, path: string): unknown {
  let cur: unknown = obj;
  for (const k of path.split('.')) {
    if (cur == null) return undefined;
    cur = (cur as Record<string, unknown>)[k];
  }
  return cur;
}

export function setPath<T>(obj: T, path: string, value: unknown): T {
  const walk = (cur: unknown, keys: string[]): unknown => {
    const [head, ...rest] = keys;
    const copy = (Array.isArray(cur) ? [...cur] : { ...((cur ?? {}) as object) }) as Record<string, unknown>;
    copy[head] = rest.length ? walk(copy[head], rest) : value;
    return copy;
  };
  return walk(obj, path.split('.')) as T;
}

export function isKeys<T>(p: Prop<T> | undefined): p is Keyframe<T>[] {
  return Array.isArray(p) && p.length > 0 && typeof p[0] === 'object' && p[0] !== null && !Array.isArray(p[0]) && 't' in (p[0] as object);
}

const lerp = (a: Value, b: Value, f: number): Value =>
  Array.isArray(a) && Array.isArray(b) ? a.map((v, i) => v + (b[i] - v) * f) : (a as number) + ((b as number) - (a as number)) * f;

export function sample<T>(p: Prop<T>, t: number): T {
  if (!isKeys(p)) return p as T;
  if (t <= p[0].t) return p[0].value;
  const last = p[p.length - 1];
  if (t >= last.t) return last.value;
  const i = p.findIndex((k, n) => t >= k.t && t < p[n + 1].t);
  const a = p[i];
  const b = p[i + 1];
  return lerp(a.value as Value, b.value as Value, (t - a.t) / (b.t - a.t)) as T;
}

const EPS = 1e-3;

export function keyIndexAt<T>(p: Prop<T>, t: number): number {
  return isKeys(p) ? p.findIndex((k) => Math.abs(k.t - t) < EPS) : -1;
}

export function withKey<T>(p: Prop<T>, t: number, value: T): Prop<T> {
  const keys = isKeys(p) ? [...p] : [{ t, value: p as T }];
  const i = keys.findIndex((k) => Math.abs(k.t - t) < EPS);
  if (i >= 0) keys[i] = { ...keys[i], value };
  else keys.push({ t, value });
  return keys.sort((a, b) => a.t - b.t);
}

export function withoutKey<T>(p: Prop<T>, i: number): Prop<T> {
  if (!isKeys(p)) return p;
  if (p.length <= 1) return p[0].value;
  return p.filter((_, n) => n !== i);
}

export function withEase<T>(p: Prop<T>, i: number, ease: Ease | undefined): Prop<T> {
  if (!isKeys(p)) return p;
  return p.map((k, n) => (n === i ? { ...k, ease } : k));
}

export function toggleAnimated<T>(p: Prop<T>, t: number): Prop<T> {
  return isKeys(p) ? sample(p, t) : [{ t, value: p as T }];
}

export const EASES: Record<string, Ease | undefined> = {
  linear: { type: 'linear' },
  ease: { type: 'bezier', outX: 0.25, outY: 0.1, inX: 0.25, inY: 1 },
  'ease-in': { type: 'bezier', outX: 0.42, outY: 0, inX: 1, inY: 1 },
  'ease-out': { type: 'bezier', outX: 0, outY: 0, inX: 0.58, inY: 1 },
  overshoot: { type: 'bezier', outX: 0.34, outY: 1.56, inX: 0.64, inY: 1 },
  hold: { type: 'hold' },
};

export function hexOf(c: Color): string {
  return '#' + c.slice(0, 3).map((v) => Math.round(Math.min(1, Math.max(0, v)) * 255).toString(16).padStart(2, '0')).join('');
}

export function colorFromHex(hex: string, a: number): Color {
  const n = parseInt(hex.slice(1), 16);
  return [(n >> 16) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255, a];
}

export function updateLayer(t: MotionTemplate, layer: Layer): MotionTemplate {
  return { ...t, layers: (t.layers ?? []).map((l) => (l.id === layer.id ? layer : l)) };
}

export type LayerCtx = {
  layer: Layer;
  time: number;
  selection: import('../selection').EditorSelection;
  onLayer(l: Layer): void;
  onSelect(s: import('../selection').EditorSelection): void;
};
