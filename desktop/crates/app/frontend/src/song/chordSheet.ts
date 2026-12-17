import type { ChordMark, LiveSong, Section, SessionItem } from '../api/models.ts';
import { parseLineChords, stripChords } from './chords.ts';
import { chordPlan, firstChordOf, keyName, keyPrefersFlats, parseKey, shiftKey, type ChordStyle } from './chordMath.ts';
import { sectionLabel, splitSlides } from './song.ts';

export type SheetLine = { chords: string; lyric: string };
export type SheetPart = { label: string; repeat: boolean; lines: SheetLine[] };
export type SheetSong = { title: string; meta: string; parts: SheetPart[] };

type Marked = { text: string; marks: ChordMark[] };

export function chordLine(text: string, marks: { column: number; chord: string }[]): SheetLine {
  let chords = '';
  for (const mark of [...marks].sort((a, b) => a.column - b.column)) {
    const at = Math.max(mark.column, chords ? chords.length + 1 : 0);
    chords = chords.padEnd(at, ' ') + mark.chord;
  }
  return { chords, lyric: text };
}

function markedLines(section: Section): Marked[] {
  if (section.chords?.length) {
    const marks = section.chords;
    return splitSlides(stripChords(section.lyrics)).flatMap((slide, si) => slide.split('\n').map((text, li) => ({ text, marks: marks.filter(m => m.slide === si && m.line === li) })));
  }
  return splitSlides(section.lyrics).flatMap((slide, si) => slide.split('\n').map((line, li) => {
    const parsed = parseLineChords(line, si, li);
    return { text: parsed.text, marks: parsed.chords };
  }));
}

const meterOf = (song: LiveSong) => song.music?.meter ?? (song.music?.bpm ? '4/4' : undefined);

function metaOf(song: LiveSong, style: ChordStyle): string {
  const capo = song.music?.capo ?? 0;
  const play = parseKey(song.key);
  const bits: string[] = [];
  if (song.key) bits.push(`Key ${song.key}`);
  if (style === 'shapes' && capo > 0 && play) {
    const shapes = shiftKey(play, -capo);
    bits.push(`Capo ${capo}, shapes in ${keyName(shapes, keyPrefersFlats(shapes))}`);
  } else if (style === 'letters' && capo > 0) bits.push(`Capo ${capo} suggested`);
  if (style === 'nashville') bits.push('Nashville numbers');
  if (song.music?.bpm) bits.push(`${song.music.bpm} BPM`);
  const meter = meterOf(song);
  if (meter) bits.push(meter);
  return bits.join(', ');
}

export function sheetSong(item: SessionItem, style: ChordStyle): SheetSong | null {
  const song = item.song;
  if (!song || !song.sections.length) return null;
  const all = song.sections.flatMap(markedLines);
  const plan = chordPlan(style, song.source_key, song.key, song.music?.capo ?? 0, firstChordOf(all.flatMap(l => l.marks.map(m => m.chord))));
  const seen = new Map<string, string>();
  const parts = song.sections.map((section): SheetPart => {
    const body = section.lyrics + JSON.stringify(section.chords ?? []);
    const repeat = seen.get(section.id) === body;
    seen.set(section.id, body);
    const lines = repeat ? [] : markedLines(section).map(line => chordLine(line.text, line.marks.map(m => ({ column: m.column, chord: plan.apply(m.chord) }))));
    return { label: sectionLabel(section), repeat, lines };
  });
  return { title: item.title || song.title || 'Song', meta: metaOf(song, style), parts };
}

export function hasChords(item: SessionItem): boolean {
  return !!item.song?.sections.some(s => s.chords?.length || /\[[A-H]/.test(s.lyrics));
}
