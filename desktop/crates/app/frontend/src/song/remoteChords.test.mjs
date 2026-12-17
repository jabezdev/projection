import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const remote = name => readFileSync(new URL(`../../../../network_server/remote/${name}`, import.meta.url), 'utf8');
const fixtures = JSON.parse(readFileSync(new URL('../../../../../fixtures/chord-math.json', import.meta.url), 'utf8'));
const { ChordMath, meterBeats } = new Function(`${remote('slides.js')}\n${remote('chords.js')}\n${remote('metronome.js').replace(/const Metronome[\s\S]*?\}\)\(\);/, '')}\nreturn { ChordMath, meterBeats };`)();

test('the phone page transposes like the desktop does', () => {
  for (const c of fixtures.transpose) assert.equal(ChordMath.transposeChord(c.chord, c.semitones, c.flats), c.out, JSON.stringify(c));
  for (const c of fixtures.nashville) assert.equal(ChordMath.nashvilleChord(c.chord, ChordMath.parseKey(c.key)), c.out, JSON.stringify(c));
  for (const c of fixtures.plans) assert.equal(ChordMath.plan(c.style, c.source, c.play, c.capo, c.first).apply(c.chord), c.out, JSON.stringify(c));
});

test('the phone page reads stored and inline chords', () => {
  const stored = ChordMath.markedSlides({ lyrics: 'Amazing grace', chords: [{ slide: 0, line: 0, column: 8, chord: 'G' }] });
  assert.deepEqual(stored, [[{ text: 'Amazing grace', marks: [{ slide: 0, line: 0, column: 8, chord: 'G' }] }]]);
  const inline = ChordMath.markedSlides({ lyrics: 'Amazing [G]grace [All] go' });
  assert.deepEqual(inline[0][0], { text: 'Amazing grace [All] go', marks: [{ slide: 0, line: 0, column: 8, chord: 'G' }] });
  assert.deepEqual(ChordMath.chordLine('Hi', [{ column: 0, chord: 'Am7' }, { column: 1, chord: 'D' }]), { chords: 'Am7 D', lyric: 'Hi' });
});

test('a metronome counts beats from the time signature', () => {
  assert.deepEqual(['4/4', '3/4', '6/8', '12/8', '7/8', undefined, 'x'].map(meterBeats), [4, 3, 2, 4, 7, 4, 4]);
});
