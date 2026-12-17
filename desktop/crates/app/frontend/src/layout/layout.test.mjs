import assert from 'node:assert/strict';
import { test } from 'node:test';
import { blankLayout, duplicate, duplicateFields, freeFieldKey, insertToken, kindOf, move, newElement, patch, reorder, resize, restyle } from './ops.ts';

test('new elements start inside the canvas and field boxes get free keys', () => {
  let layout = blankLayout('slide');
  const first = newElement('field', layout);
  layout = { ...layout, elements: [first] };
  const second = newElement('field', layout);
  assert.equal(first.content.field, 'text');
  assert.equal(second.content.field, 'field2');
  for (const e of [first, second]) assert.ok(e.x >= 0 && e.y >= 0 && e.x + e.w <= 1000 && e.y + e.h <= 1000);
  assert.equal(kindOf(newElement('qr', layout)), 'qr');
  assert.equal(kindOf(newElement('text', layout)), 'text');
});

test('resizing from a corner moves the opposite corner nowhere and never goes below the minimum', () => {
  const start = { x: 100, y: 100, w: 300, h: 200 };
  assert.deepEqual(resize(start, 'se', 50, 25, false), { x: 100, y: 100, w: 350, h: 225 });
  assert.deepEqual(resize(start, 'nw', 50, 25, false), { x: 150, y: 125, w: 250, h: 175 });
  const squeezed = resize(start, 'w', 1000, 0, false);
  assert.equal(squeezed.w, 10);
  assert.equal(squeezed.x + squeezed.w, 400);
});

test('snapping rounds to tenths only when asked', () => {
  const start = { x: 100, y: 100, w: 300, h: 200 };
  assert.equal(move(start, 7, 3, true).x, 110);
  assert.equal(move(start, 7, 3, false).x, 107);
});

test('moving keeps a corner of the box on the canvas', () => {
  const start = { x: 100, y: 100, w: 300, h: 200 };
  assert.equal(move(start, 5000, 0, false).x, 990);
  assert.equal(move(start, -5000, 0, false).x, -290);
});

test('duplicates are shifted, renamed and get their own field key', () => {
  let layout = blankLayout('slide');
  layout = { ...layout, elements: [newElement('field', layout)] };
  const { layout: next, id } = duplicate(layout, layout.elements[0].id);
  assert.equal(next.elements.length, 2);
  assert.notEqual(id, layout.elements[0].id);
  assert.deepEqual(duplicateFields(next), []);
  assert.equal(freeFieldKey(next), 'field3');
});

test('reordering swaps neighbours and stops at the ends', () => {
  let layout = blankLayout('slide');
  layout = { ...layout, elements: ['text', 'shape', 'qr'].map(k => newElement(k, layout)) };
  const [a, b] = layout.elements;
  assert.deepEqual(reorder(layout, a.id, -1), layout);
  assert.equal(reorder(layout, a.id, 1).elements[1].id, a.id);
  assert.equal(reorder(layout, b.id, -1).elements[0].id, b.id);
});

test('style changes add and remove keys', () => {
  let layout = blankLayout('slide');
  layout = { ...layout, elements: [newElement('text', layout)] };
  const id = layout.elements[0].id;
  layout = restyle(layout, id, 'size', '5');
  assert.equal(layout.elements[0].style.size, '5');
  layout = restyle(layout, id, 'size', null);
  assert.equal('size' in layout.elements[0].style, false);
  assert.equal(patch(layout, id, { x: 5 }).elements[0].x, 5);
});

test('tokens are inserted at the caret', () => {
  assert.deepEqual(insertToken('Now: ', 'song.title', null), { text: 'Now: {song.title}', caret: 17 });
  assert.equal(insertToken('ab', 'x', 1).text, 'a{x}b');
});
