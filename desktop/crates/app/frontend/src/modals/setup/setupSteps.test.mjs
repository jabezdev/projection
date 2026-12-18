import assert from 'node:assert/strict';
import { test } from 'node:test';
import { progress, setupSteps } from './setupSteps.ts';

const facts = { monitors: 1, projectionAssigned: false, shown: false, lookChanged: false, remoteOn: false };

test('a lone display explains how to connect the projector and does not tick', () => {
  const [screens] = setupSteps(facts);
  assert.equal(screens.auto, false);
  assert.match(screens.hint, /Only one display/);
});

test('steps tick themselves from what PALTO can see', () => {
  const steps = setupSteps({ monitors: 2, projectionAssigned: true, shown: true, lookChanged: true, remoteOn: true });
  assert.deepEqual(steps.map(step => step.auto), [true, true, true, false, true]);
});

test('progress counts only required steps and hand ticks', () => {
  const steps = setupSteps({ ...facts, remoteOn: true });
  assert.deepEqual(progress(steps, new Set()), { done: 0, total: 4 });
  assert.deepEqual(progress(steps, new Set(['practice', 'look'])), { done: 2, total: 4 });
});
