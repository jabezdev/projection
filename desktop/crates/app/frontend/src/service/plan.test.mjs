import { test } from 'node:test';
import assert from 'node:assert/strict';
import { parseRunSheet } from './plan/runSheet.ts';
import { parsePlanJson } from './plan/planJson.ts';
import { buildItems, lyricsToSheet, referenceCandidates } from './plan/build.ts';
import { findSong } from './plan/match.ts';

const song = (id, title, ccli) => ({ id, title, archived: false, tags: [], credits: ccli ? { ccli } : {}, current: { id: `${id}v`, number: 1, sections: [], arrangement: [] } });
const library = [song('s1', 'Amazing Grace'), song('s2', 'Oceans', '6428767'), song('s3', 'Old Archived')];
library[2].archived = true;
const options = { songs: library, translation: 'kjv', references: text => /john 3/i.test(text) ? 'John 3:16' : undefined };

test('a pasted run sheet becomes headers, songs, readings and text', () => {
  const plan = parseRunSheet(['Title: Advent 3', 'Date: 2026-12-13', 'Time: 9:30 AM', '', 'WELCOME', '10:00 - Opening prayer', '1. Amazing Grace - G', 'Scripture: John 3:16', 'Song: Never Heard - D', 'Offering:', '- Announcements'].join('\n'));
  assert.equal(plan.title, 'Advent 3');
  assert.equal(new Date(plan.scheduledAtMs).getHours(), 9);
  assert.equal(new Date(plan.scheduledAtMs).getDate(), 13);
  assert.deepEqual(plan.items.map(i => i.kind), ['header', 'line', 'line', 'scripture', 'song', 'header', 'line']);
  assert.deepEqual(plan.items[2], { kind: 'line', title: 'Amazing Grace', key: 'G' });
  assert.deepEqual(plan.items[4], { kind: 'song', title: 'Never Heard', key: 'D' });
});

test('building matches songs by title, flags reading references and keeps unknown lines as text', () => {
  const plan = parseRunSheet('Amazing Grace - A\nJohn 3:16\nOpening prayer\nSong: Never Heard');
  assert.deepEqual(referenceCandidates(plan), ['John 3:16']);
  const built = buildItems(plan, options);
  assert.deepEqual(built.rows.map(r => r.status), ['matched', 'scripture', 'text', 'missing']);
  assert.equal(built.items[0].content.songId, 's1');
  assert.equal(built.items[0].content.key, 'A');
  assert.equal(built.items[1].content.reference, 'John 3:16');
  assert.equal(built.items[3].content.kind, 'text');
  assert.match(built.items[3].notes, /not in the library/);
});

test('songs with lyrics are added to the library, split into sections', () => {
  const built = buildItems({ title: 'x', items: [{ kind: 'song', title: 'New Song', ccli: '1', author: 'A. One & B. Two', lyrics: 'Verse 1\nLine one\n\nChorus\nSing out' }] }, options);
  assert.equal(built.rows[0].status, 'new');
  const [added] = built.newSongs;
  assert.equal(added.itemId, built.items[0].id);
  assert.equal(added.song.credits.ccli, '1');
  assert.deepEqual(added.song.credits.authors.map(a => a.name), ['A. One', 'B. Two']);
  assert.deepEqual(added.song.current.sections.map(s => s.kind), ['verse', 'chorus']);
});

test('lyric headings without brackets are bracketed for the sheet parser', () => {
  assert.equal(lyricsToSheet('Verse 1\nA\n[Chorus]\nB\nPre-Chorus:\nC'), '[Verse 1]\nA\n[Chorus]\nB\n[Pre-Chorus]\nC');
});

test('songs match by CCLI first, then exact title, then a title inside the line, never archived ones', () => {
  assert.equal(findSong(library, 'Something else', 'CCLI 6428767').id, 's2');
  assert.equal(findSong(library, 'amazing grace!').id, 's1');
  assert.equal(findSong(library, 'Amazing Grace (My Chains Are Gone)').id, 's1');
  assert.equal(findSong(library, 'Old Archived'), undefined);
  assert.equal(findSong(library, 'Ocean'), undefined);
});

test('JSON plans accept a list or an object and ignore what they cannot use', () => {
  const plan = parsePlanJson(JSON.stringify({ name: 'Sunday', date: '2026-12-20T10:00:00Z', items: [{ type: 'header', title: 'Praise' }, { type: 'song', title: 'Oceans', key: 'D' }, { type: 'scripture', reference: 'Psalm 23' }, { type: 'item', title: 'Welcome', description: 'Pastor' }, 'Closing prayer', {}, 5] }));
  assert.equal(plan.title, 'Sunday');
  assert.deepEqual(plan.items.map(i => i.kind), ['header', 'song', 'scripture', 'text', 'line']);
  assert.equal(parsePlanJson('not json'), null);
  assert.equal(parsePlanJson('{"x":1}'), null);
  assert.equal(parsePlanJson('["One","Two"]').items.length, 2);
});
