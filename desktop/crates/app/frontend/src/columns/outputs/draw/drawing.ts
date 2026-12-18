export const SPAN = 10000;
export const MAX_STROKES = 48;
export const MAX_POINTS = 400;
export const STEP = 25;

export type PenKind = 'pen' | 'highlight';
export type Stroke = { kind: PenKind; color: string; points: [number, number][] };
export type Drawing = { strokes?: Stroke[]; spotlight?: [number, number] };
export type Tool = PenKind | 'spotlight';

export const colors = ['#ffd400', '#ffffff', '#ff3b30', '#34c8ff'];
export const emptyDrawing: Drawing = {};
export const isEmpty = (drawing: Drawing | undefined) => !drawing || (!drawing.strokes?.length && !drawing.spotlight);

const clamp = (value: number) => Math.min(SPAN, Math.max(0, Math.round(value)));

export function toSpan(clientX: number, clientY: number, rect: { left: number; top: number; width: number; height: number }): [number, number] {
  return [clamp((clientX - rect.left) / rect.width * SPAN), clamp((clientY - rect.top) / rect.height * SPAN)];
}

export function extend(stroke: Stroke, point: [number, number]): Stroke {
  const last = stroke.points.at(-1);
  if (last && Math.hypot(point[0] - last[0], point[1] - last[1]) < STEP) return stroke;
  if (stroke.points.length >= MAX_POINTS) return stroke;
  return { ...stroke, points: [...stroke.points, point] };
}

export function withStroke(drawing: Drawing, stroke: Stroke): Drawing {
  return { ...drawing, strokes: [...(drawing.strokes ?? []), stroke].slice(-MAX_STROKES) };
}

export function undo(drawing: Drawing): Drawing {
  return { ...drawing, strokes: (drawing.strokes ?? []).slice(0, -1) };
}

export const spotlightAt = (drawing: Drawing, spotlight: [number, number] | undefined): Drawing => ({ ...drawing, spotlight });

export const polyline = (points: [number, number][], aspect: number) => points.map(([x, y]) => `${x},${y / aspect}`).join(' ');
