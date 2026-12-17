import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { chordPlan, keyShift, nashvilleChord, parseKey, transposeChord } from "./chordMath";
import { songSheet } from "./chordSheet";

const fixtures = JSON.parse(readFileSync(new URL("../../../desktop/fixtures/chord-math.json", import.meta.url), "utf8"));

describe("chord math", () => {
  test("transposes and respells chords", () => {
    for (const c of fixtures.transpose) expect(transposeChord(c.chord, c.semitones, c.flats)).toBe(c.out);
  });
  test("measures the distance between keys", () => {
    for (const c of fixtures.keys) {
      const from = parseKey(c.from);
      const to = parseKey(c.to);
      expect(from && to ? keyShift(from, to) : null).toBe(c.shift);
    }
  });
  test("writes Nashville numbers", () => {
    for (const c of fixtures.nashville) expect(nashvilleChord(c.chord, parseKey(c.key)!)).toBe(c.out);
  });
  test("plans follow style, keys and capo", () => {
    for (const c of fixtures.plans) expect(chordPlan(c.style, c.source, c.play, c.capo, c.first).apply(c.chord)).toBe(c.out);
  });
});

describe("chord sheet", () => {
  const sections = [
    { id: "v1", kind: "verse" as const, number: 1, lyrics: "Amazing grace", chords: [{ slide: 0, line: 0, column: 0, chord: "G" }, { slide: 0, line: 0, column: 8, chord: "C" }] },
    { id: "c", kind: "chorus" as const, lyrics: "How [D]sweet" },
  ];
  const input = { title: "Grace", key: "G", playKey: "A", music: { capo: 2, bpm: 72, meter: "3/4" }, sections, arrangement: ["v1", "c", "c"] };
  test("follows the service key, capo shapes and repeats", () => {
    const letters = songSheet({ ...input, style: "letters" });
    expect(letters.meta).toBe("Key A, Capo 2 suggested, 72 BPM, 3/4");
    expect(letters.parts[0].lines).toEqual([{ chords: "A       D", lyric: "Amazing grace" }]);
    expect(letters.parts[1].lines).toEqual([{ chords: "    E", lyric: "How sweet" }]);
    expect(letters.parts[2]).toMatchObject({ repeat: true, lines: [] });
    const shapes = songSheet({ ...input, style: "shapes" });
    expect(shapes.meta).toBe("Key A, Capo 2, shapes in G, 72 BPM, 3/4");
    expect(shapes.parts[0].lines[0].chords).toBe("G       C");
    expect(songSheet({ ...input, style: "nashville" }).parts[0].lines[0].chords).toBe("1       4");
  });
});
