import assert from 'node:assert/strict';
import { test } from 'node:test';
import { onAirMessage } from './onAirMessage.ts';

const items = [{ id: 'a', title: 'Amazing Grace' }];
const base = { display: 'live', active_item_id: 'a', active_step_index: 1, active_text: 'Amazing grace,\nhow sweet the sound', frozen: false };

test('a lyric on air is read with its title, slide number and words', () => {
  assert.equal(onAirMessage(items, base), 'Live: Amazing Grace, slide 2: Amazing grace, how sweet the sound');
});

test('black, logo, clear and freeze are announced instead of the lyric', () => {
  assert.equal(onAirMessage(items, { ...base, display: 'black' }), 'Screens are black');
  assert.equal(onAirMessage(items, { ...base, display: 'logo' }), 'Screens show the logo');
  assert.equal(onAirMessage(items, { ...base, display: 'clear' }), 'Text is cleared from the screens');
  assert.equal(onAirMessage(items, { ...base, frozen: true }), 'Screens are frozen');
});

test('nothing on air, a missing item and long text are handled', () => {
  assert.equal(onAirMessage(items, { ...base, active_item_id: null }), 'Nothing is on air');
  assert.equal(onAirMessage(undefined, null), '');
  assert.equal(onAirMessage([], { ...base, active_step_index: null, active_text: '' }), 'Live: item');
  assert.ok(onAirMessage(items, { ...base, active_text: 'word '.repeat(60) }).endsWith('…'));
});
