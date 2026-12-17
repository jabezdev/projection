import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fillSelected, findReplace, numberSelected, setField } from './fields.ts';
import { findDuplicates, merge } from './duplicates.ts';
import { withProblem } from './quality.ts';

const make = (id, title, lyrics, credits = {}, tags = []) => ({ id, title, archived: false, credits, tags, current: { id: `v${id}`, number: 1, arrangement: ['s'], sections: [{ id: 's', kind: 'verse', lyrics }] } });
const songs = [
  make('1', 'Amazing Grace', 'Amazing grace how sweet the sound\nThat saved a wretch like me', { ccli: '22025' }, ['hymn']),
  make('2', 'amazing grace!', 'Amazing grace, how sweet the sound\nThat saved a wretch like me', { songbook: 'Hymnal' }, ['classic']),
  make('3', 'Other title', 'Amazing grace how sweet the sound\nThat saved a wretch like me\nI once was lost'),
  make('4', 'Tribes', 'We are one people\nUnder one sky'),
  make('5', 'Empty', ''),
];

test('editing a cell keeps a changed copy and drops it again when the value is restored', () => {
  let edits = setField(new Map(), songs[3], 'songbook', 'Hymnal');
  assert.equal(edits.get('4').credits.songbook, 'Hymnal');
  edits = setField(edits, songs[3], 'songbook', '');
  assert.equal(edits.size, 0);
  assert.equal(setField(new Map(), songs[3], 'tags', 'a, B, a').get('4').tags.join('|'), 'a|B');
  assert.equal(setField(new Map(), songs[3], 'year', 'abc').size, 0);
});

test('find and replace and fill work on every song, matching without case', () => {
  const edits = findReplace(songs, new Map(), 'songbook', 'hymnal', 'Hymns');
  assert.equal(edits.get('2').credits.songbook, 'Hymns');
  assert.equal(edits.size, 1);
  const filled = fillSelected(songs, new Map(), new Set(['3', '4']), 'copyright', 'Public domain');
  assert.deepEqual([...filled.keys()], ['3', '4']);
});

test('numbering counts up through the selected songs in list order', () => {
  const edits = numberSelected(songs, new Map(), new Set(['4', '1']), 10);
  assert.equal(edits.get('1').credits.number, '10');
  assert.equal(edits.get('4').credits.number, '11');
});

test('the same song with a different spelling or an extra line is a duplicate, other songs are not', () => {
  const groups = findDuplicates(songs);
  assert.equal(groups.length, 1);
  assert.deepEqual(groups[0].songs.map(s => s.id).sort(), ['1', '2', '3']);
});

test('merging keeps the chosen song and fills the gaps from the others', () => {
  const { keeper, archived } = merge(songs[0], [songs[1]]);
  assert.equal(keeper.credits.songbook, 'Hymnal');
  assert.equal(keeper.credits.ccli, '22025');
  assert.deepEqual(keeper.tags, ['hymn', 'classic']);
  assert.equal(archived[0].archived, true);
});

test('problems list what is missing', () => {
  assert.deepEqual(withProblem(songs, 'no-lyrics').map(s => s.id), ['5']);
  assert.equal(withProblem(songs, 'no-credit').length, 4);
});
