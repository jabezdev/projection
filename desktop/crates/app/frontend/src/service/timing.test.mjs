import assert from 'node:assert/strict';
import { test } from 'node:test';
import { lengthSeconds, lengthText, minutesOfDay, paceOf, planService, startsOf, timeText } from './timing.ts';

const nine = new Date(2026, 11, 20, 9, 0).getTime();
const minute = 60_000;
const source = (id, timing, kind = 'text') => ({ id, timing, content: { kind } });
const shown = (id, kind) => ({ id, title: id, kind });
const live = (items, shownItems = []) => ({ service: { id: 's', scheduledAtMs: nine, title: 'Sunday', items }, items: shownItems });
const none = () => null;

test('items follow each other from the service time and estimates are marked', () => {
  const plan = planService(live([source('a', { plannedS: 300 }), source('b'), source('c', { plannedS: 600 })], [shown('b', { kind: 'image', data: { path: 'x.png', options: { advance_ms: 20_000 } } })]), none);
  assert.deepEqual(plan.map(slot => [slot.startMs - nine, slot.seconds, slot.estimated]), [[0, 300, false], [300_000, 20, true], [320_000, 600, false]]);
  assert.equal(plan.at(-1).endMs - nine, 920_000);
});

test('a fixed start time wins, and an overlap with the item before it is reported', () => {
  const plan = planService(live([source('a', { plannedS: 600 }), source('b', { startMinutes: 9 * 60 + 5, plannedS: 60 })]), none);
  assert.equal(plan[1].startMs - nine, 5 * minute);
  assert.equal(plan[1].overlapS, 300);
  assert.equal(plan[1].fixed, true);
});

test('headers take no time but can carry a start time', () => {
  const plan = planService(live([source('h', { startMinutes: 9 * 60 + 30 }, 'header'), source('a', { plannedS: 60 })]), none);
  assert.equal(plan[0].seconds, 0);
  assert.equal(plan[1].startMs - nine, 30 * minute);
});

test('video lengths come from what the player has learned', () => {
  const plan = planService(live([source('v', undefined, 'media')], [shown('v', { kind: 'video', data: { path: 'a.mp4' } })]), path => path === 'a.mp4' ? 95_000 : null);
  assert.equal(plan[0].seconds, 95);
});

test('pace compares when an item went live with when it should have', () => {
  const plan = planService(live([source('a', { plannedS: 600 }), source('b', { plannedS: 600 })]), none);
  assert.equal(paceOf(plan, 'b', nine + 10 * minute, nine + 11 * minute).state, 'on');
  const behind = paceOf(plan, 'b', nine + 14 * minute, nine + 15 * minute);
  assert.deepEqual([behind.state, behind.seconds], ['behind', 240]);
  assert.equal(behind.projectedEndMs - behind.plannedEndMs, 240_000);
  assert.equal(paceOf(plan, 'b', nine + 5 * minute, nine + 6 * minute).state, 'ahead');
  assert.equal(paceOf(plan, 'a', nine, nine + 14 * minute).state, 'behind');
  assert.equal(paceOf(plan, 'zzz', nine, nine), null);
  assert.equal(paceOf(plan, 'a', null, nine), null);
});

test('starts are the timed items still to come, minus the ones the operator dismissed', () => {
  const service = live([source('a', { startMinutes: 9 * 60 }), source('b', { startMinutes: 9 * 60 + 30 }), source('c')]);
  assert.deepEqual(startsOf(service, nine - minute).map(s => s.item_id), ['a', 'b']);
  assert.deepEqual(startsOf(service, nine + 10 * minute).map(s => s.item_id), ['b']);
  assert.deepEqual(startsOf(service, nine - minute, new Set([`a@${nine}`])).map(s => s.item_id), ['b']);
  assert.deepEqual(startsOf(service, nine + 40 * 3_600_000), []);
});

test('times and lengths are read and written the way people type them', () => {
  assert.equal(minutesOfDay('09:05'), 545);
  assert.equal(minutesOfDay('9:05'), 545);
  assert.equal(minutesOfDay('25:00'), undefined);
  assert.equal(minutesOfDay('nine'), undefined);
  assert.equal(timeText(545), '09:05');
  assert.equal(lengthSeconds('4:30'), 270);
  assert.equal(lengthSeconds('5'), 300);
  assert.equal(lengthSeconds(''), undefined);
  assert.equal(lengthSeconds('1:2:3'), undefined);
  assert.equal(lengthText(270), '4:30');
});
