import type { Keyframe, Layer, LayerKind, MotionTemplate, Region, Transform } from '../../api/motion';
import { t } from '../../i18n';

export const REGIONS: Region[] = ['in', 'hold', 'out', 'update'];
export const REGION_LABEL: Record<Region, string> = { in: t("In"), hold: t("Hold"), out: t("Out"), update: t("Update") };
export function updateLength(t: MotionTemplate): number {
  return t.durationUpdate ?? 0.5;
}

export function totalLength(t: MotionTemplate): number {
  return t.durationIn + t.durationOut + updateLength(t);
}

export function regionStart(t: MotionTemplate, r: Region): number {
  if (r === 'in') return 0;
  if (r === 'update') return t.durationIn + t.durationOut;
  return t.durationIn;
}

export function regionEnd(t: MotionTemplate, r: Region): number {
  if (r === 'in' || r === 'hold') return t.durationIn;
  if (r === 'out') return t.durationIn + t.durationOut;
  return totalLength(t);
}

export function resolveRegion(t: MotionTemplate, time: number, preferred: Region): Region {
  if (time >= regionStart(t, preferred) - 1e-9 && time <= regionEnd(t, preferred) + 1e-9) return preferred;
  if (time <= t.durationIn) return 'in';
  if (time <= t.durationIn + t.durationOut) return 'out';
  return 'update';
}

export function localTime(t: MotionTemplate, r: Region, time: number): number {
  if (r === 'hold') return 0;
  return Math.max(0, time - regionStart(t, r));
}

export const DEFAULT_TRANSFORM = (t: MotionTemplate): Transform => ({
  anchor: [0, 0], position: [t.width / 2, t.height / 2], scale: [100, 100], rotation: 0, opacity: 100, skew: 0,
});

export function isKeyed(v: unknown): v is Keyframe<unknown>[] {
  return Array.isArray(v) && v.length > 0 && typeof v[0] === 'object' && v[0] !== null && !Array.isArray(v[0]);
}

export function getAt(obj: unknown, path: string): unknown {
  return path.split('.').reduce<unknown>((o, k) => (o == null ? undefined : (o as Record<string, unknown>)[k]), obj);
}

function setIn(obj: Record<string, unknown>, keys: string[], value: unknown): Record<string, unknown> {
  const [head, ...rest] = keys;
  if (!rest.length) return { ...obj, [head]: value };
  return { ...obj, [head]: setIn((obj[head] as Record<string, unknown>) ?? {}, rest, value) };
}

export function withTransform(layer: Layer, t: MotionTemplate): Layer {
  return layer.transform ? layer : { ...layer, transform: DEFAULT_TRANSFORM(t) };
}

export function setAt(layer: Layer, path: string, value: unknown): Layer {
  return setIn(layer as unknown as Record<string, unknown>, path.split('.'), value) as unknown as Layer;
}

export function propValue(t: MotionTemplate, layer: Layer, path: string): unknown {
  return getAt(withTransform(layer, t), path);
}

function mix(a: unknown, b: unknown, k: number): unknown {
  if (typeof a === 'number' && typeof b === 'number') return a + (b - a) * k;
  if (Array.isArray(a) && Array.isArray(b)) return a.map((x, i) => mix(x, b[i], k));
  return a;
}

export function sample(prop: unknown, time: number): unknown {
  if (!isKeyed(prop)) return prop;
  const keys = [...prop].sort((a, b) => a.t - b.t);
  if (time <= keys[0].t) return keys[0].value;
  const last = keys[keys.length - 1];
  if (time >= last.t) return last.value;
  const i = keys.findIndex(k => k.t > time);
  const a = keys[i - 1], b = keys[i];
  if (a.ease?.type === 'hold') return a.value;
  return mix(a.value, b.value, (time - a.t) / (b.t - a.t));
}

export function layerProps(layer: Layer): string[] {
  const props = ['transform.anchor', 'transform.position', 'transform.scale', 'transform.rotation', 'transform.opacity', 'transform.skew'];
  const k = layer.kind;
  if (k.kind === 'text') props.push('kind.color', 'kind.tracking');
  if (k.kind === 'shape') props.push('kind.fill');
  if (k.kind === 'solid') props.push('kind.color');
  return props;
}

export function propLabel(path: string): string {
  const last = path.split('.').pop() ?? path;
  return last.charAt(0).toUpperCase() + last.slice(1);
}

export function newId(): string {
  return Math.random().toString(36).slice(2, 10);
}

export function newLayer(type: LayerKind['kind'], t: MotionTemplate): Layer {
  const kinds: Record<LayerKind['kind'], LayerKind> = {
    text: { kind: 'text', field: t.fields?.[0]?.key ?? 'text', font: 'Geist', size: 64, weight: 600, color: [1, 1, 1, 1], align: 'center', boxWidth: t.width * 0.8 },
    shape: { kind: 'shape', path: { type: 'rect', w: 400, h: 200 }, fill: [1, 1, 1, 1] },
    solid: { kind: 'solid', color: [0, 0, 0, 1], w: t.width, h: t.height },
    image: { kind: 'image', src: '' },
  };
  return { id: newId(), name: type.charAt(0).toUpperCase() + type.slice(1), kind: kinds[type], inPoint: 0, outPoint: 3600, transform: DEFAULT_TRANSFORM(t) };
}

export function mapLayer(t: MotionTemplate, id: string, fn: (l: Layer) => Layer): MotionTemplate {
  return { ...t, layers: (t.layers ?? []).map(l => (l.id === id ? fn(l) : l)) };
}

export function layerBox(t: MotionTemplate, layer: Layer, time: number) {
  const tr = withTransform(layer, t).transform!;
  const pos = sample(tr.position, time) as [number, number];
  const scale = sample(tr.scale, time) as [number, number];
  const anchor = sample(tr.anchor, time) as [number, number];
  const k = layer.kind;
  let w = 200, h = 200, ox = 0, oy = 0;
  if (k.kind === 'text') {
    w = k.boxWidth || 600; h = k.size * (k.lineHeight ?? 1.3);
    ox = k.align === 'left' ? 0 : k.align === 'right' ? w : w / 2; oy = h / 2;
  }
  if (k.kind === 'solid') { w = k.w; h = k.h; }
  if (k.kind === 'shape' && k.path.type !== 'path') { w = k.path.w; h = k.path.h; }
  const [sx, sy] = scale;
  return { x: pos[0] - (anchor[0] + ox) * sx, y: pos[1] - (anchor[1] + oy) * sy, w: w * sx, h: h * sy };
}
