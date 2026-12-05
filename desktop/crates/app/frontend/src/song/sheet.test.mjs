import assert from 'node:assert/strict';
import test from 'node:test';
import { headingSpec, orderCodes, orderFromCodes, parseSheet, toSheet } from './sheet.ts';

const paste = `Morning light is breaking through
Every shadow made new

Lift our eyes
Lift our voice

Rise, rise
Sing, sing

Every burden laid to rest
In Your mercy

Lift our eyes
Lift our voice

Rise, rise
Sing, sing

You are faithful
We are here

Rise, rise
Sing, sing`;

test('headings map to part kinds, numbers and names', () => {
  assert.deepEqual(headingSpec('Verse 2'), { kind: 'verse', number: 2 });
  assert.deepEqual(headingSpec('PC'), { kind: 'pre_chorus' });
  assert.deepEqual(headingSpec('Pre-chorus'), { kind: 'pre_chorus' });
  assert.deepEqual(headingSpec('Chorus 1 (soft)'), { kind: 'chorus', number: 1, name: 'soft' });
  assert.deepEqual(headingSpec('Spoken word'), { kind: 'other', name: 'Spoken word' });
});

test('a plain paste finds verses, pre-chorus, chorus and bridge, and the sung order', () => {
  const parsed = parseSheet(paste);
  assert.deepEqual(parsed.found.map(f => f.code), ['V1', 'PC', 'C', 'V2', 'BR']);
  assert.equal(orderCodes(parsed.sections, parsed.arrangement), 'V1 PC C V2 PC C BR C');
  assert.equal(parsed.found.find(f => f.code === 'C').auto, 'repeats 3 times');
});

test('the sheet round-trips with headings, repeats and slide breaks', () => {
  const first = parseSheet(paste);
  const sheet = toSheet(first.sections, first.arrangement);
  assert.match(sheet, /^\[Verse 1\]\nMorning light/);
  assert.match(sheet, /\[Chorus\]\n\n\[Bridge\]/);
  const again = parseSheet(sheet, first.sections);
  assert.deepEqual(again.arrangement, first.arrangement);
  assert.deepEqual(again.sections.map(s => s.lyrics), first.sections.map(s => s.lyrics));
});

test('blank lines inside a headed part start new slides', () => {
  const parsed = parseSheet('[Verse 1]\nA\nB\n\nC\nD\n[Chorus]\nE');
  assert.equal(parsed.sections[0].lyrics, 'A\nB\n\nC\nD');
  assert.equal(parsed.at(4).slide, 1);
  assert.equal(parsed.at(6).sectionId, parsed.sections[1].id);
});

test('lines per slide re-chunks every part', () => {
  const parsed = parseSheet('[Verse 1]\nA\nB\nC\nD\nE', [], 2);
  assert.equal(parsed.sections[0].lyrics, 'A\nB\n\nC\nD\n\nE');
});

test('typed order codes map back to parts', () => {
  const parsed = parseSheet(paste);
  assert.equal(orderCodes(parsed.sections, orderFromCodes('v1 c c b', parsed.sections)), 'V1 C C BR');
});
