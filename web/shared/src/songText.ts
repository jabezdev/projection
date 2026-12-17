import { formatInlineChords, parseInlineChords, type ChordMark } from "./chords";
import { parseLyrics } from "./lyrics";
import { labelToSection, newId, sectionLabel, type Section } from "./sections";

function extractSectionRichness(raw: string): {
  lyrics: string;
  chords?: ChordMark[];
  lineLanguages?: string[];
  notes?: string;
  slideNotes?: string[];
} {
  const blocks = raw.replace(/\r\n?/g, "\n").split(/\n[ \t]*\n(?:[ \t]*\n)*/);
  const slides: string[] = [];
  const lineLangs: string[] = [];
  const slideNotes: string[] = [];
  let sectionNote: string | undefined;

  for (const block of blocks) {
    const lines = block.split("\n").map((l) => l.trim()).filter(Boolean);
    if (!lines.length) continue;
    const lyricLines: string[] = [];
    const blockNotes: string[] = [];
    for (const line of lines) {
      if (line.startsWith("//")) {
        const note = line.slice(2).trim();
        if (note) blockNotes.push(note);
        continue;
      }
      const langMatch = /^>([a-zA-Z]{2,8}):\s*(.+)$/.exec(line);
      if (langMatch) {
        lyricLines.push(langMatch[2].trim());
        lineLangs.push(langMatch[1].toLowerCase());
        continue;
      }
      if (line.startsWith(">")) {
        lyricLines.push(line.slice(1).trim());
        lineLangs.push("translation");
        continue;
      }
      lyricLines.push(line);
      lineLangs.push("");
    }
    if (!lyricLines.length && blockNotes.length && !slides.length) {
      sectionNote = sectionNote ? `${sectionNote}\n${blockNotes.join("\n")}` : blockNotes.join("\n");
    } else if (lyricLines.length) {
      slides.push(lyricLines.join("\n"));
      slideNotes.push(blockNotes.join("\n"));
    }
  }

  const joined = slides.join("\n\n");
  const { lyrics, chords } = parseInlineChords(joined);
  while (slideNotes.length && !slideNotes[slideNotes.length - 1]) slideNotes.pop();
  const hasLangs = lineLangs.some(Boolean);
  return {
    lyrics,
    ...(chords.length ? { chords } : {}),
    ...(hasLangs ? { lineLanguages: lineLangs } : {}),
    ...(sectionNote ? { notes: sectionNote } : {}),
    ...(slideNotes.length ? { slideNotes } : {}),
  };
}

export function formatSectionBody(section: Section): string {
  const withChords = formatInlineChords(section.lyrics.trim(), section.chords);
  const slides = withChords.replace(/\r\n?/g, "\n").split(/\n[ \t]*\n(?:[ \t]*\n)*/).filter((s) => s.trim());
  const out: string[] = [];
  if (section.notes?.trim()) out.push(`// ${section.notes.trim()}`);
  let lineCursor = 0;
  slides.forEach((slide, slideIdx) => {
    const lines: string[] = [];
    const note = section.slideNotes?.[slideIdx]?.trim();
    if (note) lines.push(`// ${note}`);
    for (const rawLine of slide.split("\n")) {
      const lang = section.lineLanguages?.[lineCursor] ?? "";
      lineCursor++;
      if (lang === "translation") lines.push(`> ${rawLine}`);
      else if (lang) lines.push(`>${lang}: ${rawLine}`);
      else lines.push(rawLine);
    }
    out.push(lines.join("\n"));
  });
  return out.join("\n\n");
}

export function songToText(sections: Section[]): string {
  return sections.map((s) => `[${sectionLabel(s)}]\n${formatSectionBody(s)}`).join("\n\n");
}

const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();

export function textToSong(text: string, current: { sections: Section[]; arrangement: string[] }): { sections: Section[]; arrangement: string[] } {
  const sections: Section[] = [];
  const added: string[] = [];
  for (const parsed of parseLyrics(text)) {
    const rich = extractSectionRichness(parsed.lyrics);
    const repeat = sections.find((s) => same(sectionLabel(s), parsed.label));
    if (repeat) {
      if (repeat.lyrics.trim() !== rich.lyrics.trim()) repeat.lyrics = `${repeat.lyrics}\n\n${rich.lyrics}`;
      continue;
    }
    const existing = current.sections.find((s) => same(sectionLabel(s), parsed.label));
    if (existing) {
      const next: Section = { ...existing, lyrics: rich.lyrics };
      if (rich.chords) next.chords = rich.chords; else delete next.chords;
      if (rich.lineLanguages) next.lineLanguages = rich.lineLanguages; else delete next.lineLanguages;
      if (rich.notes) next.notes = rich.notes; else delete next.notes;
      if (rich.slideNotes) next.slideNotes = rich.slideNotes; else delete next.slideNotes;
      sections.push(next);
    } else {
      const section: Section = { id: newId(), ...labelToSection(parsed.label), ...rich };
      sections.push(section);
      added.push(section.id);
    }
  }
  const kept = new Set(sections.map((s) => s.id));
  return { sections, arrangement: [...current.arrangement.filter((id) => kept.has(id)), ...added] };
}
