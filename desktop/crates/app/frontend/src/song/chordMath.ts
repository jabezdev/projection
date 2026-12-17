export type ChordStyle = 'letters' | 'shapes' | 'nashville';
export type Key = { tonic: number; minor: boolean };
export type ChordPlan = { unchanged: boolean; apply: (chord: string) => string };

const SHARP_NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'];
const FLAT_NAMES = ['C', 'Db', 'D', 'Eb', 'E', 'F', 'Gb', 'G', 'Ab', 'A', 'Bb', 'B'];
const DEGREES = ['1', 'b2', '2', 'b3', '3', '4', 'b5', '5', 'b6', '6', 'b7', '7'];
const FLAT_MAJOR_TONICS = [5, 10, 3, 8, 1, 6];
const NATURALS: Record<string, number> = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11, H: 11 };

const mod12 = (n: number) => ((n % 12) + 12) % 12;

type Note = { pitch: number; flat: boolean };
type Split = { root: Note; suffix: string; bass: Note | null };

function parseNote(text: string): { note: Note; rest: string } | null {
  const letter = text[0];
  if (!letter || !(letter in NATURALS)) return null;
  const mark = text[1];
  let shift = 0;
  let used = 1;
  if (mark === '#' || mark === '♯') { shift = 1; used = 2; }
  else if ((mark === 'b' || mark === '♭') && letter !== 'H') { shift = -1; used = 2; }
  return { note: { pitch: mod12(NATURALS[letter] + shift), flat: shift < 0 }, rest: text.slice(used) };
}

function split(chord: string): Split | null {
  const head = parseNote(chord.trim());
  if (!head) return null;
  const slash = head.rest.lastIndexOf('/');
  if (slash !== -1) {
    const bass = parseNote(head.rest.slice(slash + 1));
    if (bass && bass.rest === '') return { root: head.note, suffix: head.rest.slice(0, slash), bass: bass.note };
  }
  return { root: head.note, suffix: head.rest, bass: null };
}

export function parseKey(text: string | null | undefined): Key | null {
  const head = parseNote((text ?? '').trim());
  if (!head) return null;
  if (['', 'maj', 'major', 'M'].includes(head.rest)) return { tonic: head.note.pitch, minor: false };
  if (['m', 'min', 'minor', '-'].includes(head.rest)) return { tonic: head.note.pitch, minor: true };
  return null;
}

export const keyPrefersFlats = (key: Key) => FLAT_MAJOR_TONICS.includes(key.minor ? (key.tonic + 3) % 12 : key.tonic);
export const keyName = (key: Key, flats: boolean) => `${(flats ? FLAT_NAMES : SHARP_NAMES)[key.tonic]}${key.minor ? 'm' : ''}`;
export const keyShift = (from: Key, to: Key) => mod12(to.tonic - from.tonic);
export const shiftKey = (key: Key, semitones: number): Key => ({ tonic: mod12(key.tonic + semitones), minor: key.minor });

export function transposeChord(chord: string, semitones: number, flats?: boolean | null): string {
  const parts = split(chord);
  if (!parts) return chord;
  const useFlats = flats ?? parts.root.flat;
  const move = (note: Note) => (useFlats ? FLAT_NAMES : SHARP_NAMES)[mod12(note.pitch + semitones)];
  return `${move(parts.root)}${parts.suffix}${parts.bass ? `/${move(parts.bass)}` : ''}`;
}

export function nashvilleChord(chord: string, key: Key): string {
  const parts = split(chord);
  if (!parts) return chord;
  const tonic = key.minor ? (key.tonic + 3) % 12 : key.tonic;
  const degree = (note: Note) => DEGREES[mod12(note.pitch - tonic)];
  return `${degree(parts.root)}${parts.suffix}${parts.bass ? `/${degree(parts.bass)}` : ''}`;
}

export function inferKey(firstChord: string | null | undefined): Key | null {
  const parts = split(firstChord ?? '');
  if (!parts) return null;
  return { tonic: parts.root.pitch, minor: (parts.suffix.startsWith('m') && !parts.suffix.startsWith('maj')) || parts.suffix.startsWith('-') };
}

export function firstChordOf(chords: Iterable<string>): string | null {
  for (const chord of chords) if (split(chord)) return chord;
  return null;
}

export function chordPlan(style: ChordStyle, sourceKey: string | null | undefined, playKey: string | null | undefined, capo: number, firstChord?: string | null): ChordPlan {
  const source = parseKey(sourceKey) ?? inferKey(firstChord);
  const play = parseKey(playKey);
  const moved = source && play ? keyShift(source, play) : 0;
  const shift = mod12(moved - (style === 'shapes' ? Math.min(Math.max(capo, 0), 11) : 0));
  if (style === 'nashville') {
    return source ? { unchanged: false, apply: (chord) => nashvilleChord(chord, source) } : { unchanged: true, apply: (chord) => chord };
  }
  if (shift === 0) return { unchanged: true, apply: (chord) => chord };
  const flats = source ? keyPrefersFlats(shiftKey(source, shift)) : null;
  return { unchanged: false, apply: (chord) => transposeChord(chord, shift, flats) };
}
