import assert from 'node:assert/strict';
import test from 'node:test';
import { CAMERA_MODES, ITEM_NAME, KIND_ICON, KIND_NAME, WEB_SIZES, isScreenKind, sourceNeedsStepControls } from './liveSources.ts';

const kinds = ['screen', 'window', 'camera', 'ndi', 'phone', 'web', 'slideshow'];

test('every kind of live source has a name and an icon', () => {
  for (const kind of kinds) {
    assert.ok(KIND_NAME[kind] && ITEM_NAME[kind] && KIND_ICON[kind], kind);
  }
});

test('only screens and windows use the screen capture method', () => {
  assert.deepEqual(kinds.filter(isScreenKind), ['screen', 'window']);
});

test('slide decks get previous and next, other pages do not', () => {
  const web = id => ({ kind: 'web', id, name: 'x' });
  assert.ok(sourceNeedsStepControls(web('https://docs.google.com/presentation/d/abc/edit')));
  assert.ok(sourceNeedsStepControls(web('https://www.canva.com/design/DAF/token/view')));
  assert.ok(!sourceNeedsStepControls(web('https://youtu.be/abcdefghijk')));
  assert.ok(!sourceNeedsStepControls({ kind: 'camera', id: 'docs.google.com/presentation', name: 'x' }));
});

test('picture sizes are written the way the desktop app reads them', () => {
  for (const mode of CAMERA_MODES) assert.match(mode, /^\d+x\d+@\d+$/);
  for (const size of WEB_SIZES) assert.match(size, /^\d+x\d+$/);
});
