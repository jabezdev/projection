import { describe, expect, test } from "bun:test";
import { formatInlineChords, formatLrcTime, isChord, parseInlineChords, parseLrcTime, stripChords } from "./chords";
import { effectiveArrangement, expandAutoChorus, type Section } from "./sections";
import { songToText, textToSong } from "./songText";

describe("chords and timings", () => {
  test("detects chords and leaves non-chord bracketed text intact", () => {
    expect(isChord("G")).toBe(true);
    expect(isChord("C#m7/G#")).toBe(true);
    expect(isChord("Bbsus4")).toBe(true);
    expect(isChord("N.C.")).toBe(true);
    expect(isChord("Chorus")).toBe(false);
    expect(isChord("2x")).toBe(false);
  });

  test("parses, strips, and formats inline chords", () => {
    const raw = "Amazing [G]grace how [C]sweet the [G/B]sound\n[All] Saved a [D7]wretch";
    const parsed = parseInlineChords(raw);
    expect(parsed.lyrics).toBe("Amazing grace how sweet the sound\n[All] Saved a wretch");
    expect(stripChords(raw)).toBe(parsed.lyrics);
    expect(formatInlineChords(parsed.lyrics, parsed.chords)).toBe(raw);
  });

  test("parses and formats LRC timestamps", () => {
    expect(parseLrcTime("01:05.25")).toBe(65_250);
    expect(parseLrcTime("[00:12.5]")).toBe(12_500);
    expect(formatLrcTime(65_250)).toBe("01:05.25");
  });

  test("round-trips chords, languages, and notes through songText", () => {
    const raw = "[Verse 1]\n// Acoustic intro\n\n// Softly\nAmazing [G]grace\n>es: Sublime [C]gracia";
    const built = textToSong(raw, { sections: [], arrangement: [] });
    expect(built.sections[0].lyrics).toBe("Amazing grace\nSublime gracia");
    expect(built.sections[0].notes).toBe("Acoustic intro");
    expect(built.sections[0].slideNotes).toEqual(["Softly"]);
    expect(built.sections[0].lineLanguages).toEqual(["", "es"]);
    expect(built.sections[0].chords).toEqual([
      { slide: 0, line: 0, column: 8, chord: "G" },
      { slide: 0, line: 1, column: 8, chord: "C" },
    ]);
    expect(songToText(built.sections)).toBe(raw);
  });

  test("expands auto-chorus and named arrangements", () => {
    const sections: Section[] = [
      { id: "v1", kind: "verse", number: 1, lyrics: "one" },
      { id: "c", kind: "chorus", lyrics: "chorus" },
      { id: "v2", kind: "verse", number: 2, lyrics: "two" },
    ];
    expect(expandAutoChorus(sections, ["v1", "v2"])).toEqual(["v1", "c", "v2", "c"]);
    expect(effectiveArrangement({ sections, arrangement: ["v1", "v2"], autoChorus: true, arrangements: [{ id: "short", name: "Short", sections: ["v1"] }] }, "short")).toEqual(["v1", "c"]);
  });
});
