import { expect, test } from 'bun:test';
import { extend, isEmpty, toSpan, undo, withStroke, MAX_POINTS, MAX_STROKES, SPAN } from './drawing.ts';

const stroke = { kind: 'pen', color: '#ffd400', points: [[0, 0]] };

test('pointer positions become fractions of the pad and stay inside it', () => {
  const rect = { left: 100, top: 50, width: 400, height: 200 };
  expect(toSpan(300, 150, rect)).toEqual([SPAN / 2, SPAN / 2]);
  expect(toSpan(-40, 900, rect)).toEqual([0, SPAN]);
});

test('a stroke skips tiny moves and stops growing at its limit', () => {
  expect(extend(stroke, [5, 5])).toBe(stroke);
  expect(extend(stroke, [200, 0]).points).toHaveLength(2);
  let long = stroke;
  for (let i = 1; i < MAX_POINTS + 20; i++) long = extend(long, [i * 30, 0]);
  expect(long.points).toHaveLength(MAX_POINTS);
});

test('strokes are capped, undone one at a time and count as marks', () => {
  let drawing = {};
  expect(isEmpty(drawing)).toBe(true);
  for (let i = 0; i < MAX_STROKES + 5; i++) drawing = withStroke(drawing, stroke);
  expect(drawing.strokes).toHaveLength(MAX_STROKES);
  expect(undo(drawing).strokes).toHaveLength(MAX_STROKES - 1);
  expect(isEmpty({ spotlight: [1, 1] })).toBe(false);
  expect(isEmpty(undo(withStroke({}, stroke)))).toBe(true);
});
