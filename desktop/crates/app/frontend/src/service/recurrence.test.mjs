import { test } from 'node:test';
import assert from 'node:assert/strict';
import { occurrences, planAhead, repeatValue } from './recurrence.ts';

const at = (y, m, d, h = 10, min = 0) => new Date(y, m - 1, d, h, min).getTime();
const sunday = { id: 't', name: 'Sunday', title: 'Sunday Service', weekday: 0, startMinutes: 600, parts: [] };

test('a weekly template lists each coming Sunday at the usual time', () => {
  const dates = occurrences({ ...sunday, repeat: { everyWeeks: 1 } }, new Date(2026, 11, 18, 9), 3);
  assert.deepEqual(dates, [at(2026, 12, 20), at(2026, 12, 27), at(2027, 1, 3)]);
});

test('today only counts while its start time is still ahead', () => {
  const template = { ...sunday, repeat: { everyWeeks: 1 } };
  assert.equal(occurrences(template, new Date(2026, 11, 20, 9), 1)[0], at(2026, 12, 20));
  assert.equal(occurrences(template, new Date(2026, 11, 20, 11), 2)[0], at(2026, 12, 27));
});

test('every second week keeps to the weeks counted from the first date', () => {
  const template = { ...sunday, repeat: { everyWeeks: 2, fromMs: at(2026, 12, 20) } };
  assert.deepEqual(occurrences(template, new Date(2026, 11, 14), 5), [at(2026, 12, 20), at(2027, 1, 3), at(2027, 1, 17)]);
  assert.deepEqual(occurrences(template, new Date(2026, 11, 1), 3), [at(2026, 12, 6), at(2026, 12, 20)]);
});

test('the nth or last weekday of the month', () => {
  const first = { ...sunday, repeat: { monthlyNth: 1 } };
  assert.deepEqual(occurrences(first, new Date(2026, 11, 1), 10), [at(2026, 12, 6), at(2027, 1, 3), at(2027, 2, 7)]);
  const last = { ...sunday, repeat: { monthlyNth: 5 } };
  assert.deepEqual(occurrences(last, new Date(2026, 11, 1), 10), [at(2026, 12, 27), at(2027, 1, 31)]);
});

test('templates without a day or a repeat plan nothing', () => {
  assert.deepEqual(occurrences({ ...sunday, repeat: undefined }, new Date(2026, 11, 1), 4), []);
  assert.deepEqual(occurrences({ ...sunday, weekday: undefined, repeat: { everyWeeks: 1 } }, new Date(2026, 11, 1), 4), []);
});

test('planning ahead marks dates that already have a service with that name', () => {
  const template = { ...sunday, repeat: { everyWeeks: 1 } };
  const rows = planAhead([template], [{ title: 'Sunday Service', scheduledAtMs: at(2026, 12, 20, 9) }, { title: 'Other', scheduledAtMs: at(2026, 12, 27) }], new Date(2026, 11, 18), 2);
  assert.deepEqual(rows.map(r => r.exists), [true, false]);
});

test('the template editor shows the stored repeat', () => {
  assert.equal(repeatValue(undefined), 'none');
  assert.equal(repeatValue({ everyWeeks: 2 }), 'week-2');
  assert.equal(repeatValue({ monthlyNth: 5 }), 'month-last');
});
