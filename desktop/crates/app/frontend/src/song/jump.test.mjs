import assert from 'node:assert/strict';
import { test } from 'node:test';
import { jumpStep, targetOf } from './jump.ts';

const key = (code, shift = false) => ({ code, shift, ctrl: false, alt: false });
const section = (id, kind, number, lyrics) => ({ id, kind, number, lyrics });
const item = { id: 'i', kind: { kind: 'text', data: { steps: [] } }, song: { sections: [
  section('v1', 'verse', 1, 'a\n\nb'), section('c', 'chorus', undefined, 'c1\n\nc2'), section('v2', 'verse', 2, 'd'), section('c', 'chorus', undefined, 'c1\n\nc2'),
] } };

test('digits are verses, Shift and a letter pick the kind, a digit right after refines the number', () => {
  assert.deepEqual(targetOf(key('Digit2'), null, 0), { kind: 'verse', number: 2 });
  assert.deepEqual(targetOf(key('Numpad3'), null, 0), { kind: 'verse', number: 3 });
  assert.deepEqual(targetOf(key('KeyC', true), null, 0), { kind: 'chorus' });
  assert.deepEqual(targetOf(key('Digit2'), { target: { kind: 'chorus' }, at: 0 }, 500), { kind: 'chorus', number: 2 });
  assert.deepEqual(targetOf(key('Digit2'), { target: { kind: 'chorus' }, at: 0 }, 5000), { kind: 'verse', number: 2 });
  assert.equal(targetOf(key('KeyC'), null, 0), null);
  assert.equal(targetOf({ ...key('KeyC', true), ctrl: true }, null, 0), null);
});

test('a jump goes to the next matching part after the current slide, then wraps', () => {
  assert.equal(jumpStep(item, { kind: 'verse', number: 2 }, 0), 4);
  assert.equal(jumpStep(item, { kind: 'chorus' }, 0), 2);
  assert.equal(jumpStep(item, { kind: 'chorus' }, 2), 5);
  assert.equal(jumpStep(item, { kind: 'chorus' }, 5), 2);
  assert.equal(jumpStep(item, { kind: 'bridge' }, 0), null);
  assert.equal(jumpStep(item, { kind: 'verse', number: 1 }, null), 0);
});
