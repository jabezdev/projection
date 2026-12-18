import assert from 'node:assert/strict';
import { test } from 'node:test';
import { nearestZoom, normalizePrefs, stepZoom, touchActive, zoomDirection } from './displayPrefs.ts';

test('zoom steps stay inside 80 to 200 and 0 resets', () => {
  assert.equal(stepZoom(100, 1), 110);
  assert.equal(stepZoom(100, -1), 90);
  assert.equal(stepZoom(200, 1), 200);
  assert.equal(stepZoom(80, -1), 80);
  assert.equal(stepZoom(175, 0), 100);
  assert.equal(stepZoom(118, 1), 150);
});

test('stored values that are not steps snap to the nearest one', () => {
  assert.equal(nearestZoom(140), 150);
  assert.equal(nearestZoom(Number.NaN), 100);
  assert.deepEqual(normalizePrefs({ zoom: 999, touch: 'maybe', reduceMotion: 'yes' }), { zoom: 200, touch: 'auto', reduceMotion: false, highContrast: false });
  assert.deepEqual(normalizePrefs(null), { zoom: 100, touch: 'auto', reduceMotion: false, highContrast: false });
});

test('touch sizes follow the mode and the main pointer', () => {
  assert.equal(touchActive('auto', true), true);
  assert.equal(touchActive('auto', false), false);
  assert.equal(touchActive('on', false), true);
  assert.equal(touchActive('off', true), false);
});

test('only Ctrl with plus, minus or zero zooms', () => {
  const key = (key, extra = {}) => ({ key, ctrlKey: true, metaKey: false, altKey: false, ...extra });
  assert.equal(zoomDirection(key('=')), 1);
  assert.equal(zoomDirection(key('+')), 1);
  assert.equal(zoomDirection(key('-')), -1);
  assert.equal(zoomDirection(key('0')), 0);
  assert.equal(zoomDirection(key('k')), null);
  assert.equal(zoomDirection(key('=', { ctrlKey: false })), null);
  assert.equal(zoomDirection(key('=', { altKey: true })), null);
});
