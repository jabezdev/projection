import assert from 'node:assert/strict';
import { test } from 'node:test';
import { nextOccurrence } from './untilTime.ts';

test('a time of day counts to today if it is ahead and tomorrow if it has passed', () => {
  const now = new Date(2026, 11, 20, 9, 15, 30).getTime();
  assert.equal(nextOccurrence('10:00', now), new Date(2026, 11, 20, 10, 0).getTime());
  assert.equal(nextOccurrence('9:15', now), new Date(2026, 11, 21, 9, 15).getTime());
  assert.equal(nextOccurrence('09:16', now), new Date(2026, 11, 20, 9, 16).getTime());
});

test('anything that is not a time of day is refused', () => {
  const now = Date.now();
  for (const bad of ['', '25:00', '10:60', 'noon', '10', '10:5']) assert.equal(nextOccurrence(bad, now), null);
});
