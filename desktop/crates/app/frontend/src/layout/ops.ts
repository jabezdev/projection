import { newId } from '../api/models.ts';
import type { Element, ElementContent, Layout, LookChanges } from '../api/layout.ts';

export const WHOLE = 1000;
export const MIN_SIZE = 10;

export type Handle = 'nw' | 'n' | 'ne' | 'e' | 'se' | 's' | 'sw' | 'w';
export type Rect = { x: number; y: number; w: number; h: number };
export type ElementKind = 'text' | 'field' | 'image' | 'qr' | 'shape';

export const KIND_LABELS: Record<ElementKind, string> = { text: 'Text', field: 'Field', image: 'Image', qr: 'QR code', shape: 'Shape' };

export function kindOf(element: Element): ElementKind {
  const content = element.content;
  if (content.type === 'text') return content.field ? 'field' : 'text';
  return content.type;
}

function content(kind: ElementKind, layout: Layout): ElementContent {
  switch (kind) {
    case 'text': return { type: 'text', text: 'Text' };
    case 'field': return { type: 'text', text: 'Type here', field: freeFieldKey(layout) };
    case 'image': return { type: 'image', path: '', fit: 'contain' };
    case 'qr': return { type: 'qr', data: 'https://' };
    case 'shape': return { type: 'shape', radius: 0 };
  }
}

export function freeFieldKey(layout: Layout) {
  const used = new Set(layout.elements.map(e => e.content.type === 'text' ? e.content.field : undefined));
  if (!used.has('text')) return 'text';
  let n = 2;
  while (used.has(`field${n}`)) n++;
  return `field${n}`;
}

const START: Record<ElementKind, Rect> = {
  text: { x: 250, y: 400, w: 500, h: 150 },
  field: { x: 250, y: 400, w: 500, h: 150 },
  image: { x: 350, y: 300, w: 300, h: 533 },
  qr: { x: 400, y: 300, w: 200, h: 355 },
  shape: { x: 250, y: 420, w: 500, h: 120 },
};

export function newElement(kind: ElementKind, layout: Layout): Element {
  const box = START[kind];
  const count = layout.elements.length;
  const style: LookChanges = kind === 'shape' ? { boxColor: '#000000', boxOpacity: '60' } : kind === 'text' || kind === 'field' ? { size: '4', vertical: 'center' } : {};
  const nudge = (count % 6) * 20;
  return { id: newId(), name: KIND_LABELS[kind], x: box.x + nudge, y: box.y + nudge, w: box.w, h: box.h, style, content: content(kind, layout) };
}

export const clamp = (n: number, low: number, high: number) => Math.min(high, Math.max(low, n));

export function snap(value: number, on: boolean, step = 10) {
  return on ? Math.round(value / step) * step : Math.round(value);
}

export function resize(start: Rect, handle: Handle, dx: number, dy: number, snapOn: boolean): Rect {
  let { x, y, w, h } = start;
  if (handle.includes('e')) w = start.w + dx;
  if (handle.includes('s')) h = start.h + dy;
  if (handle.includes('w')) { x = start.x + dx; w = start.w - dx; }
  if (handle.includes('n')) { y = start.y + dy; h = start.h - dy; }
  if (w < MIN_SIZE) { if (handle.includes('w')) x -= MIN_SIZE - w; w = MIN_SIZE; }
  if (h < MIN_SIZE) { if (handle.includes('n')) y -= MIN_SIZE - h; h = MIN_SIZE; }
  return { x: snap(x, snapOn), y: snap(y, snapOn), w: snap(w, snapOn) || MIN_SIZE, h: snap(h, snapOn) || MIN_SIZE };
}

export function move(start: Rect, dx: number, dy: number, snapOn: boolean): Rect {
  return { ...start, x: clamp(snap(start.x + dx, snapOn), -start.w + MIN_SIZE, WHOLE - MIN_SIZE), y: clamp(snap(start.y + dy, snapOn), -start.h + MIN_SIZE, WHOLE - MIN_SIZE) };
}

export function patch(layout: Layout, id: string, change: Partial<Element>): Layout {
  return { ...layout, elements: layout.elements.map(e => e.id === id ? { ...e, ...change } : e) };
}

export function restyle(layout: Layout, id: string, key: string, value: string | null): Layout {
  return { ...layout, elements: layout.elements.map(e => {
    if (e.id !== id) return e;
    const style = { ...e.style };
    if (value === null || value === '') delete style[key]; else style[key] = value;
    return { ...e, style };
  }) };
}

export function remove(layout: Layout, id: string): Layout {
  return { ...layout, elements: layout.elements.filter(e => e.id !== id) };
}

export function duplicate(layout: Layout, id: string): { layout: Layout; id: string | null } {
  const index = layout.elements.findIndex(e => e.id === id);
  if (index < 0) return { layout, id: null };
  const source = layout.elements[index];
  const copy: Element = structuredClone(source);
  copy.id = newId();
  copy.name = `${source.name} copy`;
  copy.x += 20;
  copy.y += 20;
  if (copy.content.type === 'text' && copy.content.field) copy.content = { ...copy.content, field: freeFieldKey(layout) };
  const elements = [...layout.elements];
  elements.splice(index + 1, 0, copy);
  return { layout: { ...layout, elements }, id: copy.id };
}

export function reorder(layout: Layout, id: string, by: -1 | 1): Layout {
  const index = layout.elements.findIndex(e => e.id === id);
  const to = index + by;
  if (index < 0 || to < 0 || to >= layout.elements.length) return layout;
  const elements = [...layout.elements];
  [elements[index], elements[to]] = [elements[to], elements[index]];
  return { ...layout, elements };
}

export function nudge(element: Element, dx: number, dy: number): Partial<Element> {
  return { x: element.x + dx, y: element.y + dy };
}

export function insertToken(text: string, token: string, at: number | null) {
  const place = at === null ? text.length : clamp(at, 0, text.length);
  return { text: `${text.slice(0, place)}{${token}}${text.slice(place)}`, caret: place + token.length + 2 };
}

export function fieldKeys(layout: Layout): string[] {
  return layout.elements.flatMap(e => e.content.type === 'text' && e.content.field ? [e.content.field] : []);
}

export function duplicateFields(layout: Layout): string[] {
  const keys = fieldKeys(layout);
  return keys.filter((key, i) => keys.indexOf(key) !== i);
}

export function blankLayout(kind: Layout['kind']): Layout {
  return { kind, elements: [] };
}
