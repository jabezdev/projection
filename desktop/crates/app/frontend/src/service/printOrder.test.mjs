import assert from 'node:assert/strict';
import { test } from 'node:test';
import { orderOf, orderText } from './printOrder.ts';

const names = { code: section => section.id.toUpperCase(), label: section => section.id === 'v' ? 'Verse 1' : 'Chorus' };
const nine = new Date(2026, 11, 20, 9, 0).getTime();
const live = {
  service: { id: 's', title: 'Sunday', scheduledAtMs: nine, leader: 'Ana', items: [
    { id: 'h', title: 'Worship', content: { kind: 'header' } },
    { id: 'a', content: { kind: 'song', songId: 'x', key: 'G' }, notes: 'Slow start' },
    { id: 'b', title: 'Welcome', content: { kind: 'text', steps: ['Good morning', ''] } },
    { id: 'c', content: { kind: 'scripture', reference: 'John 3:16', translation: 'kjv' } },
  ] },
  items: [
    { id: 'h', title: 'Worship', kind: { kind: 'section', data: {} } },
    { id: 'a', title: 'Amazing Grace', kind: { kind: 'text', data: { steps: [] } }, song: { credits: { ccli: '22025' }, sections: [{ id: 'v', lyrics: 'Amazing grace' }, { id: 'c', lyrics: 'Chorus line' }, { id: 'v', lyrics: 'Amazing grace' }] } },
    { id: 'b', title: 'Welcome', kind: { kind: 'text', data: { steps: ['Good morning', ''] } } },
    { id: 'c', title: 'John 3:16 (KJV)', kind: { kind: 'text', data: { steps: ['For God so loved'] } } },
  ],
};
const plan = new Map([['h', { startMs: nine, seconds: 0, estimated: true }], ['a', { startMs: nine, seconds: 240, estimated: false }]]);

test('the order lists sections and items with kind, key, CCLI and the play order of a song', () => {
  const blocks = orderOf(live, null, { times: false, notes: false, lyrics: false }, names);
  assert.deepEqual(blocks.map(b => [b.title, b.kind, b.section]), [['Worship', 'Section', true], ['Amazing Grace', 'Song (key G, CCLI 22025)', false], ['Welcome', 'Text', false], ['John 3:16 (KJV)', 'John 3:16 (KJV)', false]]);
  assert.equal(blocks[1].order, 'V C V');
  assert.equal(blocks[1].notes, undefined);
  assert.deepEqual(blocks[1].words, []);
});

test('options add times, notes and each lyric section once, and scripture text is left out', () => {
  const blocks = orderOf(live, plan, { times: true, notes: true, lyrics: true }, names);
  assert.equal(blocks[1].time, new Date(nine).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' }));
  assert.equal(blocks[0].time !== undefined, true);
  assert.equal(blocks[1].notes, 'Slow start');
  assert.deepEqual(blocks[1].words, [{ label: 'Verse 1', text: 'Amazing grace' }, { label: 'Chorus', text: 'Chorus line' }]);
  assert.deepEqual(blocks[2].words, [{ text: 'Good morning' }]);
  assert.deepEqual(blocks[3].words, []);
});

test('the copied text has a heading and one entry per item', () => {
  const text = orderText(live, orderOf(live, null, { times: false, notes: true, lyrics: false }, names));
  const lines = text.split('\n');
  assert.equal(lines[0], 'Sunday');
  assert.ok(lines.includes('WORSHIP'));
  assert.ok(lines.includes('Amazing Grace (Song (key G, CCLI 22025))'));
  assert.ok(lines.includes('   Order: V C V'));
  assert.ok(lines.includes('   Notes: Slow start'));
  assert.ok(!text.includes('·'));
});
