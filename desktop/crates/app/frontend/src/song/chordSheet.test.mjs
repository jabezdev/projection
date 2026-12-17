import assert from 'node:assert/strict';
import test from 'node:test';
import { chordLine, sheetSong } from './chordSheet.ts';

test('chords sit above their words and never touch', () => {
  assert.deepEqual(chordLine('Amazing grace how sweet', [{ column: 8, chord: 'G' }, { column: 14, chord: 'C' }]), { chords: '        G     C', lyric: 'Amazing grace how sweet' });
  assert.equal(chordLine('Hi', [{ column: 0, chord: 'Am7' }, { column: 1, chord: 'D' }]).chords, 'Am7 D');
  assert.equal(chordLine('', [{ column: 0, chord: 'G' }]).chords, 'G');
});

const song = (key, source, capo) => ({
  id: '1', title: 'Grace', kind: { kind: 'text', data: { steps: [] } },
  song: {
    song_id: 's', version_id: 'v', key, source_key: source, music: { capo, bpm: 72, meter: '3/4' },
    sections: [
      { id: 'v1', kind: 'verse', number: 1, lyrics: 'Amazing grace', chords: [{ slide: 0, line: 0, column: 0, chord: 'G' }, { slide: 0, line: 0, column: 8, chord: 'C' }] },
      { id: 'c', kind: 'chorus', lyrics: 'How [D]sweet' },
      { id: 'c', kind: 'chorus', lyrics: 'How [D]sweet' },
    ],
  },
});

test('a sheet follows the service key, capo shapes and repeats', () => {
  const letters = sheetSong(song('A', 'G', 2), 'letters');
  assert.equal(letters.meta, 'Key A, Capo 2 suggested, 72 BPM, 3/4');
  assert.deepEqual(letters.parts[0].lines, [{ chords: 'A       D', lyric: 'Amazing grace' }]);
  assert.deepEqual(letters.parts[1].lines, [{ chords: '    E', lyric: 'How sweet' }]);
  assert.equal(letters.parts[2].repeat, true);
  assert.deepEqual(letters.parts[2].lines, []);
  const shapes = sheetSong(song('A', 'G', 2), 'shapes');
  assert.equal(shapes.meta, 'Key A, Capo 2, shapes in G, 72 BPM, 3/4');
  assert.equal(shapes.parts[0].lines[0].chords, 'G       C');
  assert.equal(sheetSong(song('A', 'G', 2), 'nashville').parts[0].lines[0].chords, '1       4');
});
