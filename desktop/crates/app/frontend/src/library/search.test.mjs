import assert from 'node:assert/strict';
import { test } from 'node:test';
import { searchLibrary } from './search.ts';

const make = (id, title, lyrics = [], extra = {}) => ({ id, title, archived: false, credits: extra.credits ?? {}, tags: extra.tags ?? [], current: { id: `v${id}`, number: 1, arrangement: [], sections: lyrics.map((text, i) => ({ id: `${id}s${i}`, kind: 'verse', lyrics: text })) } });
const songs = [
  make('1', 'Amazing Grace', ['Amazing grace, how sweet the sound\nThat saved a wretch like me', 'I once was lost, but now am found\nWas blind, but now I see'], { credits: { number: '204', songbook: 'Songs of Comfort', authors: [{ name: 'John Newton' }] }, tags: ['hymn'] }),
  make('2', 'Grace Alone', ['Grace alone, the cross is enough']),
  make('3', 'Tribes', ['We are one people']),
  make('4', 'Béni soit ton nom', ['Béni soit ton nom\nAujourd’hui']),
  make('5', 'Ten Thousand Reasons', ['Bless the Lord, O my soul'], { credits: { number: '012', songbook: 'Hymnal' } }),
];
const media = [{ id: '9', title: 'Welcome loop', kind: 'video', path: 'C:\\Media\\grace-intro.mp4' }];
const titles = results => results.map(r => r.kind === 'song' ? r.song.title : r.media.title);

test('every word must match, titles starting with the query rank first', () => {
  assert.deepEqual(titles(searchLibrary('grace', songs, media)), ['Grace Alone', 'Amazing Grace', 'Welcome loop']);
  assert.deepEqual(searchLibrary('amazing grace', songs, media).map(r => r.song?.id), ['1']);
});

test('media matches by file name, and an empty query lists everything', () => {
  assert.equal(searchLibrary('intro', songs, media)[0].media.id, '9');
  assert.equal(searchLibrary('', songs, media).length, 6);
  assert.equal(searchLibrary('nothing here', songs, media).length, 0);
});

test('typos still find the song, short words stay exact', () => {
  assert.equal(searchLibrary('amzing grce', songs, []).at(0)?.song.id, '1');
  assert.equal(searchLibrary('tribs', songs, []).at(0)?.song.id, '3');
  assert.equal(searchLibrary('wretch lyke me', songs, []).at(0)?.song.id, '1');
  assert.equal(searchLibrary('grx', songs, []).length, 0);
});

test('accents, case and punctuation are ignored', () => {
  assert.equal(searchLibrary('BENI soit', songs, []).at(0)?.song.id, '4');
  assert.equal(searchLibrary('aujourd hui', songs, []).at(0)?.song.id, '4');
});

test('a lyric search lands on the slide and line that matched', () => {
  const [result] = searchLibrary('lost but now am found', songs, []);
  assert.equal(result.song.id, '1');
  assert.deepEqual(result.hit, { sectionId: '1s1', slide: 0, text: 'I once was lost, but now am found' });
  assert.equal(searchLibrary('amazing', songs, [])[0].hit, undefined);
});

test('song numbers and songbook codes find the song first', () => {
  assert.equal(searchLibrary('204', songs, [])[0].song.id, '1');
  assert.equal(searchLibrary('soc204', songs, [])[0].song.id, '1');
  assert.equal(searchLibrary('songsofcomfort204', songs, [])[0].song.id, '1');
  assert.equal(searchLibrary('12', songs, [])[0].song.id, '5');
  assert.equal(searchLibrary('hymnal 12', songs, [])[0].song.id, '5');
});

test('authors, tags and songbooks are searched', () => {
  assert.equal(searchLibrary('newton', songs, [])[0].song.id, '1');
  assert.equal(searchLibrary('hymn', songs, [])[0].song.id, '1');
});

test('song lyrics are searched consistently by quick-add and the Library pickers', () => {
  const library = [make('l', 'A song', ['How sweet the sound'])];
  assert.equal(searchLibrary('sweet sound', library, [])[0].song.id, 'l');
  assert.equal(searchLibrary('a sound', library, [])[0].song.id, 'l');
});
