import { test } from 'node:test';
import assert from 'node:assert/strict';
import { recordNotice, clearNotices, currentNotices, noticesText } from './noticeLog.ts';

test('an immediate repeat is skipped', () => {
  clearNotices();
  recordNotice({ title: 'Saved', detail: 'once' }, 1);
  recordNotice({ title: 'Saved', detail: 'once' }, 2);
  assert.equal(currentNotices().length, 1);
});

test('the log keeps the newest forty notices, newest first', () => {
  clearNotices();
  for (let n = 0; n < 50; n++) recordNotice({ title: 'Notice', detail: String(n) }, n);
  assert.equal(currentNotices().length, 40);
  assert.equal(currentNotices()[0].detail, '49');
  assert.equal(currentNotices().at(-1).detail, '10');
});

test('the copied text lists each notice with its detail underneath', () => {
  assert.match(noticesText([{ title: 'T', detail: 'D', at: 0 }]), /T\n {4}D/);
});
