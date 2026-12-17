import assert from 'node:assert/strict';
import { test } from 'node:test';
import { listText, presetRange, rangeMs } from './usageRange.ts';

const now = new Date(2026, 11, 18);

test('presets are whole local days ending today or at the end of last month', () => {
  assert.deepEqual(presetRange('month', now), { from: '2026-12-01', to: '2026-12-18' });
  assert.deepEqual(presetRange('last-month', now), { from: '2026-11-01', to: '2026-11-30' });
  assert.deepEqual(presetRange('year', now), { from: '2026-01-01', to: '2026-12-18' });
  assert.deepEqual(presetRange('six-months', now), { from: '2026-06-18', to: '2026-12-18' });
});

test('last month works across a year boundary', () => {
  assert.deepEqual(presetRange('last-month', new Date(2027, 0, 5)), { from: '2026-12-01', to: '2026-12-31' });
});

test('a range includes the whole last day and rejects backwards or empty dates', () => {
  const [from, to] = rangeMs({ from: '2026-11-01', to: '2026-11-30' });
  assert.equal(from, new Date(2026, 10, 1).getTime());
  assert.equal(to, new Date(2026, 11, 1).getTime());
  assert.equal(rangeMs({ from: '2026-11-30', to: '2026-11-01' }), null);
  assert.equal(rangeMs({ from: '', to: '2026-11-01' }), null);
});

test('the copied list is tab separated for a spreadsheet', () => {
  assert.equal(listText([{ ccli: '22025', title: 'Amazing Grace', count: 3 }, { ccli: null, title: 'Home made', count: 1 }]), '22025\tAmazing Grace\t3\n\tHome made\t1');
});
