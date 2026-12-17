import assert from 'node:assert/strict';
import { test } from 'node:test';
import { songFromOnline, tidyOnline } from './online.ts';

const found = { id: 1, title: 'Amazing Grace', artist: 'Choir', lyrics: 'amazing grace, how sweet the sound\r\nthat saved a wretch like me\n\n\n\ni once was lost\nbut now am found\n\namazing grace, how sweet the sound\nthat saved a wretch like me' };

test('fetched lyrics become a song with verses and a repeated chorus found for the operator', () => {
  const song = songFromOnline(found);
  assert.equal(song.title, 'Amazing Grace');
  assert.deepEqual(song.tags, ['online']);
  assert.equal(song.credits.ccli, undefined);
  assert.equal(song.current.arrangement.length, 3);
  assert.equal(song.current.sections[0].lyrics.startsWith('Amazing grace, how sweet the sound\nThat saved'), true);
  assert.equal(song.current.sections.some(s => s.lyrics.includes('I once was lost')), true);
});

test('blank runs are collapsed and lines trimmed', () => {
  assert.equal(tidyOnline('  a  \n\n\n\n b '), 'a\n\nb');
});
