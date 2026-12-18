import assert from 'node:assert/strict';
import { test } from 'node:test';
import { allActions, searchActions } from './actionSearch.ts';

const catalog = [
  { id: 'next', label: 'Next slide', group: 'go', access: 'navigate', stateful: false, params: [] },
  { id: 'black', label: 'Black', group: 'screen', access: 'operate', stateful: true, params: [] },
  { id: 'timer_start', label: 'Start the stage timer', group: 'stage', access: 'operate', stateful: false, params: [{ name: 'seconds', number: true }] },
];
const bindings = { version: 4, bindings: [
  { trigger: { device: 'key', key: 'b', ctrl: false, alt: false, shift: false }, action: 'black' },
  { trigger: { device: 'key', key: 'ArrowRight', ctrl: false, alt: false, shift: false }, action: 'next' },
] };

test('typing finds actions, and a state action offers switch, on and off', () => {
  const found = searchActions('black', catalog, bindings);
  assert.deepEqual(found.map(r => r.label), ['Black: switch', 'Black: turn on', 'Black: turn off']);
  assert.deepEqual(found.map(r => r.action), [{ action: 'black' }, { action: 'black', on: true }, { action: 'black', on: false }]);
  assert.equal(found[0].detail, 'B');
});

test('every word must match, and actions that need values are left to macros and the API', () => {
  assert.deepEqual(searchActions('next sl', catalog, bindings).map(r => r.label), ['Next slide']);
  assert.deepEqual(searchActions('timer', catalog, bindings), []);
  assert.deepEqual(searchActions('', catalog, bindings), []);
  assert.equal(allActions(catalog, bindings).length, 4);
});

test('an action without a key says so', () => {
  assert.equal(searchActions('next', catalog, null)[0].detail, 'Not bound to a key');
});
