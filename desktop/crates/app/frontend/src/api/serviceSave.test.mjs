import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ServiceSaves } from './serviceSave.ts';

const service = { id: 's', title: 'Sunday', scheduledAtMs: 1, items: [{ id: 'a', content: { kind: 'text', steps: ['Words'] } }] };

test('save completion requires the applied document, independent of JSON field order', async () => {
  const saves = new ServiceSaves();
  const pending = saves.expect(service);
  let done = false;
  pending.applied.then(() => { done = true; });
  saves.observe({ ...service, title: 'Earlier save' });
  saves.observe({ ...service, id: 'other' });
  await Promise.resolve();
  assert.equal(done, false);
  saves.observe({ items: service.items, notes: undefined, scheduledAtMs: 1, title: 'Sunday', id: 's' });
  await pending.applied;
  assert.equal(done, true);
});

test('matching item order and content are required', async () => {
  const saves = new ServiceSaves();
  const next = { ...service, items: [...service.items, { id: 'b', content: { kind: 'header' } }] };
  const pending = saves.expect(next);
  let done = false;
  pending.applied.then(() => { done = true; });
  saves.observe({ ...next, items: [...next.items].reverse() });
  await Promise.resolve();
  assert.equal(done, false);
  saves.observe(next);
  await pending.applied;
});

test('cancelled saves clean up their timers, and missing updates report an error', async () => {
  const saves = new ServiceSaves();
  const cancelled = saves.expect(service);
  cancelled.cancel();
  await cancelled.applied;
  await assert.rejects(saves.expect(service, 5).applied, /did not receive/);
  saves.clear();
});
