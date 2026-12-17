'use strict';

const ChordMath = (() => {
  const SHARP = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'];
  const FLAT = ['C', 'Db', 'D', 'Eb', 'E', 'F', 'Gb', 'G', 'Ab', 'A', 'Bb', 'B'];
  const DEGREES = ['1', 'b2', '2', 'b3', '3', '4', 'b5', '5', 'b6', '6', 'b7', '7'];
  const FLAT_MAJOR = [5, 10, 3, 8, 1, 6];
  const NATURALS = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11, H: 11 };
  const mod12 = n => ((n % 12) + 12) % 12;
  const ROOT_ONLY = /^[A-H][#b♯♭]?$/;
  const CHORD_BODY = /^[A-H][#b♯♭]?(?:maj|min|dim|aug|sus|add|dom|no|m|M|°|ø|\+|-|13|11|9|7|6|5|4|2|b5|#5|b9|#9|#11|b13|♭5|♯5|♭9|♯9|♯11|♭13|\(no3\)|\(no5\)|\(add9\)|\(b5\)|\(#5\)|\(b9\)|\(#9\)|\/9|\/6)*$/;

  function isChord(token) {
    const raw = String(token).trim();
    if (!raw || raw.length > 24 || /\s/.test(raw)) return false;
    if (raw === 'N.C.' || raw === 'NC' || raw === 'n.c.') return true;
    const slash = raw.indexOf('/');
    if (slash !== -1 && ROOT_ONLY.test(raw.slice(slash + 1))) return slash > 0 && CHORD_BODY.test(raw.slice(0, slash));
    return CHORD_BODY.test(raw);
  }

  function parseNote(text) {
    const letter = text[0];
    if (!letter || !(letter in NATURALS)) return null;
    const mark = text[1];
    let shift = 0, used = 1;
    if (mark === '#' || mark === '♯') { shift = 1; used = 2; }
    else if ((mark === 'b' || mark === '♭') && letter !== 'H') { shift = -1; used = 2; }
    return { note: { pitch: mod12(NATURALS[letter] + shift), flat: shift < 0 }, rest: text.slice(used) };
  }

  function split(chord) {
    const head = parseNote(String(chord).trim());
    if (!head) return null;
    const slash = head.rest.lastIndexOf('/');
    if (slash !== -1) {
      const bass = parseNote(head.rest.slice(slash + 1));
      if (bass && bass.rest === '') return { root: head.note, suffix: head.rest.slice(0, slash), bass: bass.note };
    }
    return { root: head.note, suffix: head.rest, bass: null };
  }

  function parseKey(text) {
    const head = parseNote(String(text || '').trim());
    if (!head) return null;
    if (['', 'maj', 'major', 'M'].includes(head.rest)) return { tonic: head.note.pitch, minor: false };
    if (['m', 'min', 'minor', '-'].includes(head.rest)) return { tonic: head.note.pitch, minor: true };
    return null;
  }

  const prefersFlats = key => FLAT_MAJOR.includes(key.minor ? (key.tonic + 3) % 12 : key.tonic);
  const keyName = (key, flats) => (flats ? FLAT : SHARP)[key.tonic] + (key.minor ? 'm' : '');
  const keyShift = (from, to) => mod12(to.tonic - from.tonic);
  const shiftKey = (key, semitones) => ({ tonic: mod12(key.tonic + semitones), minor: key.minor });

  function transposeChord(chord, semitones, flats) {
    const parts = split(chord);
    if (!parts) return chord;
    const useFlats = flats == null ? parts.root.flat : flats;
    const move = note => (useFlats ? FLAT : SHARP)[mod12(note.pitch + semitones)];
    return move(parts.root) + parts.suffix + (parts.bass ? '/' + move(parts.bass) : '');
  }

  function nashvilleChord(chord, key) {
    const parts = split(chord);
    if (!parts) return chord;
    const tonic = key.minor ? (key.tonic + 3) % 12 : key.tonic;
    const degree = note => DEGREES[mod12(note.pitch - tonic)];
    return degree(parts.root) + parts.suffix + (parts.bass ? '/' + degree(parts.bass) : '');
  }

  function inferKey(chord) {
    const parts = split(chord || '');
    if (!parts) return null;
    return { tonic: parts.root.pitch, minor: (parts.suffix.startsWith('m') && !parts.suffix.startsWith('maj')) || parts.suffix.startsWith('-') };
  }

  function firstChordOf(chords) {
    return chords.find(chord => isChord(chord)) || null;
  }

  function plan(style, sourceKey, playKey, capo, firstChord) {
    const source = parseKey(sourceKey) || inferKey(firstChord);
    const play = parseKey(playKey);
    const moved = source && play ? keyShift(source, play) : 0;
    const shift = mod12(moved - (style === 'shapes' ? Math.min(Math.max(capo, 0), 11) : 0));
    if (style === 'nashville') return source ? { unchanged: false, apply: chord => nashvilleChord(chord, source) } : { unchanged: true, apply: chord => chord };
    if (shift === 0) return { unchanged: true, apply: chord => chord };
    const flats = source ? prefersFlats(shiftKey(source, shift)) : null;
    return { unchanged: false, apply: chord => transposeChord(chord, shift, flats) };
  }

  function chordLine(text, marks) {
    let chords = '';
    for (const mark of [...marks].sort((a, b) => a.column - b.column)) {
      const at = Math.max(mark.column, chords ? chords.length + 1 : 0);
      chords = chords.padEnd(at, ' ') + mark.chord;
    }
    return { chords, lyric: text };
  }

  function inlineLine(line, slide, index) {
    let text = '', column = 0, i = 0;
    const marks = [];
    while (i < line.length) {
      if (line[i] === '[') {
        const close = line.indexOf(']', i + 1);
        if (close !== -1 && isChord(line.slice(i + 1, close))) {
          marks.push({ slide, line: index, column, chord: line.slice(i + 1, close).trim() });
          i = close + 1;
          continue;
        }
      }
      text += line[i]; column += 1; i += 1;
    }
    return { text, marks };
  }

  function markedSlides(section) {
    const slides = splitSlides(section.lyrics);
    const marks = section.chords || [];
    return slides.map((slide, si) => slide.split('\n').map((line, li) => {
      const parsed = inlineLine(line, si, li);
      return marks.length ? { text: parsed.text, marks: marks.filter(m => m.slide === si && m.line === li) } : parsed;
    }));
  }

  return { parseKey, keyName, prefersFlats, shiftKey, transposeChord, nashvilleChord, inferKey, firstChordOf, plan, chordLine, markedSlides };
})();
