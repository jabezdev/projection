import type { Keyframe, MotionTemplate } from '../../api/motion';
import { getAt, isKeyed, mapLayer, propValue, sample, setAt, withTransform } from './model';

export type KeyRef = { layerId: string; path: string; index: number };

export const keyId = (r: KeyRef) => `${r.layerId}|${r.path}|${r.index}`;

export function parseKey(s: string): KeyRef {
  const [layerId, path, index] = s.split('|');
  return { layerId, path, index: Number(index) };
}

function layerProp(t: MotionTemplate, layerId: string, path: string) {
  const layer = (t.layers ?? []).find(l => l.id === layerId);
  return layer ? getAt(withTransform(layer, t), path) : undefined;
}

function writeProp(t: MotionTemplate, layerId: string, path: string, value: unknown): MotionTemplate {
  return mapLayer(t, layerId, l => setAt(withTransform(l, t), path, value));
}

export function toggleAnimated(t: MotionTemplate, layerId: string, path: string, time: number): MotionTemplate {
  const layer = (t.layers ?? []).find(l => l.id === layerId);
  if (!layer) return t;
  const cur = propValue(t, layer, path);
  if (isKeyed(cur)) return writeProp(t, layerId, path, sample(cur, time));
  return writeProp(t, layerId, path, [{ t: time, value: cur }]);
}

export function setKeyAt(t: MotionTemplate, layerId: string, path: string, time: number, value: unknown, tol: number): MotionTemplate {
  const cur = layerProp(t, layerId, path);
  if (!isKeyed(cur)) return writeProp(t, layerId, path, [{ t: time, value }]);
  const keys = cur as Keyframe<unknown>[];
  const i = keys.findIndex(k => Math.abs(k.t - time) <= tol);
  const next = i >= 0 ? keys.map((k, j) => (j === i ? { ...k, value } : k)) : [...keys, { t: time, value }].sort((a, b) => a.t - b.t);
  return writeProp(t, layerId, path, next);
}

export function moveKeys(t: MotionTemplate, refs: KeyRef[], dt: number, max: number): MotionTemplate {
  let out = t;
  const groups = new Map<string, KeyRef[]>();
  refs.forEach(r => groups.set(`${r.layerId}|${r.path}`, [...(groups.get(`${r.layerId}|${r.path}`) ?? []), r]));
  groups.forEach((list, k) => {
    const [layerId, path] = k.split('|');
    const cur = layerProp(out, layerId, path);
    if (!isKeyed(cur)) return;
    const set = new Set(list.map(r => r.index));
    out = writeProp(out, layerId, path, (cur as Keyframe<unknown>[]).map((kf, i) => (set.has(i) ? { ...kf, t: Math.min(max, Math.max(0, kf.t + dt)) } : kf)));
  });
  return out;
}

export function sortKeys(t: MotionTemplate): MotionTemplate {
  return { ...t, layers: (t.layers ?? []).map(l => sortLayer(t, l)) };
}

function sortLayer(t: MotionTemplate, l: MotionTemplate['layers'] extends (infer L)[] | undefined ? L : never) {
  let out = l;
  for (const path of ['transform.anchor', 'transform.position', 'transform.scale', 'transform.rotation', 'transform.opacity', 'transform.skew', 'kind.color', 'kind.fill', 'kind.tracking']) {
    const v = getAt(withTransform(out, t), path);
    if (isKeyed(v)) out = setAt(withTransform(out, t), path, [...(v as Keyframe<unknown>[])].sort((a, b) => a.t - b.t));
  }
  return out;
}

export function deleteKeys(t: MotionTemplate, refs: KeyRef[]): MotionTemplate {
  let out = t;
  const groups = new Map<string, Set<number>>();
  refs.forEach(r => groups.set(`${r.layerId}|${r.path}`, (groups.get(`${r.layerId}|${r.path}`) ?? new Set()).add(r.index)));
  groups.forEach((set, k) => {
    const [layerId, path] = k.split('|');
    const cur = layerProp(out, layerId, path);
    if (!isKeyed(cur)) return;
    const rest = (cur as Keyframe<unknown>[]).filter((_, i) => !set.has(i));
    out = writeProp(out, layerId, path, rest.length ? rest : (cur as Keyframe<unknown>[])[0].value);
  });
  return out;
}

export function copyKeys(t: MotionTemplate, refs: KeyRef[]): Keyframe<unknown>[] {
  const out: Keyframe<unknown>[] = [];
  refs.forEach(r => {
    const cur = layerProp(t, r.layerId, r.path);
    if (isKeyed(cur)) out.push((cur as Keyframe<unknown>[])[r.index]);
  });
  const min = Math.min(...out.map(k => k.t));
  return out.map(k => ({ ...k, t: k.t - min }));
}

export function pasteKeys(t: MotionTemplate, layerId: string, path: string, time: number, clip: Keyframe<unknown>[]): MotionTemplate {
  let out = t;
  clip.forEach(k => { out = setKeyAt(out, layerId, path, time + k.t, k.value, 0.0001); });
  return out;
}
