import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { chordPlan, keyShift, nashvilleChord, parseKey, transposeChord } from './chordMath.ts';

const fixtures = JSON.parse(readFileSync(new URL('../../../../../fixtures/chord-math.json', import.meta.url), 'utf8'));

test('transposes and respells chords', () => {
  for (const c of fixtures.transpose) assert.equal(transposeChord(c.chord, c.semitones, c.flats), c.out, JSON.stringify(c));
});

test('measures the distance between keys', () => {
  for (const c of fixtures.keys) {
    const from = parseKey(c.from);
    const to = parseKey(c.to);
    assert.equal(from && to ? keyShift(from, to) : null, c.shift, JSON.stringify(c));
  }
});

test('writes Nashville numbers', () => {
  for (const c of fixtures.nashville) assert.equal(nashvilleChord(c.chord, parseKey(c.key)), c.out, JSON.stringify(c));
});

test('plans follow style, keys and capo', () => {
  for (const c of fixtures.plans) assert.equal(chordPlan(c.style, c.source, c.play, c.capo, c.first).apply(c.chord), c.out, JSON.stringify(c));
});
