import assert from 'node:assert/strict';
import { test } from 'node:test';
import { editLibrarySlide, editServiceSlide, libraryTarget, replaceSlide } from './quickEdit.ts';

const version = { id: 'v', number: 1, arrangement: ['a', 'b', 'b'], sections: [{ id: 'a', kind: 'verse', number: 1, lyrics: 'Amazing grace\nhow swete\n\nThat saved' }, { id: 'b', kind: 'chorus', lyrics: 'Praise Him' }] };
const plain = { songId: 's' };

test('one slide of a part is replaced and its neighbours stay', () => {
  assert.equal(replaceSlide('one\n\ntwo\n\nthree', 1, ' 2a \n\n 2b '), 'one\n\n2a\n2b\n\nthree');
});

test('a fix for this service only becomes a variation of that one part', () => {
  const next = editServiceSlide(plain, version, 0, 0, 'Amazing grace\nhow sweet');
  assert.deepEqual(next.arrangement.map(e => e.variation?.lyrics), ['Amazing grace\nhow sweet\n\nThat saved', undefined, undefined]);
  assert.deepEqual(next.arrangement.map(e => e.sectionId), ['a', 'b', 'b']);
});

test('only the occurrence you fixed changes when a part is sung twice', () => {
  const next = editServiceSlide(plain, version, 2, 0, 'Praise Him always');
  assert.deepEqual(next.arrangement.map(e => e.variation?.lyrics), [undefined, undefined, 'Praise Him always']);
});

test('putting the original words back drops the variation and the custom order', () => {
  const edited = editServiceSlide(plain, version, 0, 0, 'Amazing grace\nhow sweet');
  const back = editServiceSlide(edited, version, 0, 0, 'Amazing grace\nhow swete');
  assert.equal(back.arrangement, undefined);
});

test('an empty slide is refused, and a changed service part cannot be written to the library', () => {
  assert.equal(editServiceSlide(plain, version, 0, 0, '  \n '), null);
  const edited = editServiceSlide(plain, version, 0, 0, 'Amazing grace\nhow sweet');
  assert.equal(libraryTarget(edited, version, 0), null);
  assert.equal(libraryTarget(edited, version, 1), 'b');
  assert.equal(libraryTarget(plain, version, 0), 'a');
});

test('the library song gets the corrected slide in the part that was shown', () => {
  const song = { id: 's', title: 'x', archived: false, credits: {}, tags: [], current: version };
  const next = editLibrarySlide(song, 'a', 0, 'Amazing grace\nhow sweet');
  assert.equal(next.current.sections[0].lyrics, 'Amazing grace\nhow sweet\n\nThat saved');
  assert.equal(song.current.sections[0].lyrics.includes('swete'), true);
});
