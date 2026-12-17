import { stripChords, parseInlineChords, type ChordMark } from "./chords";
import { chordPlan, firstChordOf, keyName, keyPrefersFlats, parseKey, shiftKey, type ChordStyle } from "./chordMath";
import { splitSlides } from "./lyrics";
import { effectiveArrangement, sectionLabel, type Section } from "./sections";

export type SheetLine = { chords: string; lyric: string };
export type SheetPart = { label: string; repeat: boolean; lines: SheetLine[] };
export type SheetSong = { title: string; meta: string; parts: SheetPart[] };
export type SheetInput = {
  title: string;
  key?: string;
  playKey?: string;
  music?: { capo?: number; bpm?: number; meter?: string };
  sections: Section[];
  arrangement: string[];
  autoChorus?: boolean;
  style: ChordStyle;
};

type Marked = { text: string; marks: ChordMark[] };

export function chordLine(text: string, marks: { column: number; chord: string }[]): SheetLine {
  let chords = "";
  for (const mark of [...marks].sort((a, b) => a.column - b.column)) {
    const at = Math.max(mark.column, chords ? chords.length + 1 : 0);
    chords = chords.padEnd(at, " ") + mark.chord;
  }
  return { chords, lyric: text };
}

function markedLines(section: Section): Marked[] {
  const { lyrics, chords } = section.chords?.length ? { lyrics: stripChords(section.lyrics), chords: section.chords } : parseInlineChords(section.lyrics);
  return splitSlides(lyrics).flatMap((slide, si) => slide.split("\n").map((text, li) => ({ text, marks: chords.filter((m) => m.slide === si && m.line === li) })));
}

function metaOf(input: SheetInput, key: string | undefined): string {
  const capo = input.music?.capo ?? 0;
  const play = parseKey(key);
  const bits: string[] = [];
  if (key) bits.push(`Key ${key}`);
  if (input.style === "shapes" && capo > 0 && play) {
    const shapes = shiftKey(play, -capo);
    bits.push(`Capo ${capo}, shapes in ${keyName(shapes, keyPrefersFlats(shapes))}`);
  } else if (input.style === "letters" && capo > 0) bits.push(`Capo ${capo} suggested`);
  if (input.style === "nashville") bits.push("Nashville numbers");
  if (input.music?.bpm) bits.push(`${input.music.bpm} BPM`);
  if (input.music?.meter) bits.push(input.music.meter);
  return bits.join(", ");
}

export function songSheet(input: SheetInput): SheetSong {
  const order = effectiveArrangement({ sections: input.sections, arrangement: input.arrangement, autoChorus: input.autoChorus }, undefined);
  const arranged = order.flatMap((id) => input.sections.filter((s) => s.id === id).slice(0, 1));
  const all = arranged.flatMap(markedLines);
  const key = input.playKey?.trim() || input.key?.trim() || undefined;
  const plan = chordPlan(input.style, input.key, key, input.music?.capo ?? 0, firstChordOf(all.flatMap((l) => l.marks.map((m) => m.chord))));
  const seen = new Set<string>();
  const parts = arranged.map((section): SheetPart => {
    const repeat = seen.has(section.id);
    seen.add(section.id);
    const lines = repeat ? [] : markedLines(section).map((line) => chordLine(line.text, line.marks.map((m) => ({ column: m.column, chord: plan.apply(m.chord) }))));
    return { label: sectionLabel(section), repeat, lines };
  });
  return { title: input.title, meta: metaOf(input, key), parts };
}
