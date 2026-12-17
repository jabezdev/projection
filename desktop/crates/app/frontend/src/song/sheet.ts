import { newId, type ChordMark, type Section, type SectionKind } from '../api/models.ts';
import { formatLineChords, parseLineChords } from './chords.ts';
import { sectionCode, sectionLabel, slides as slidesOf } from './song.ts';

export type Found = { id: string; code: string; label: string; auto: string | null; slides: number; line: number };
export type Parsed = { sections: Section[]; arrangement: string[]; found: Found[]; at: (line: number) => { sectionId: string; slide: number } | null };
type Spec = { kind: SectionKind; number?: number; name?: string };
type Block = { heading?: Spec; slides: string[][]; line: number; lines: number[] };

const HEADING = /^\s*\[(.+?)\]\s*$/;
const aliases: [RegExp, SectionKind][] = [
  [/^(pre[- ]?chorus|pre[- ]?coro|pc)$/, 'pre_chorus'],
  [/^(verse|verso|strophe|talata|куплет|v)$/, 'verse'],
  [/^(chorus|coro|refrain|estribillo|koro|припев|c)$/, 'chorus'],
  [/^(bridge|puente|tulay|бридж|b|br)$/, 'bridge'],
  [/^(intro|i)$/, 'intro'],
  [/^(outro|o|ending|coda|final)$/, 'outro'],
  [/^(tag|t)$/, 'tag'],
];

export function headingSpec(text: string): Spec {
  const named = /^(.*?)\s*\((.+)\)\s*$/.exec(text.trim());
  const body = (named ? named[1] : text).trim();
  const m = /^(.*?)\s*(\d+)?$/.exec(body.toLowerCase())!;
  const kind = aliases.find(([re]) => re.test(m[1].trim()))?.[1];
  if (!kind) return { kind: 'other', name: text.trim() };
  return { kind, ...(m[2] ? { number: Number(m[2]) } : {}), ...(named ? { name: named[2].trim() } : {}) };
}

const specKey = (s: Spec) => `${s.kind}|${s.number ?? ''}|${(s.name ?? '').toLowerCase()}`;

export function formatSectionBody(section: Section): string {
  const slideList = slidesOf(section);
  const blocks: string[] = [];
  if (section.notes?.trim()) blocks.push(`// ${section.notes.trim()}`);
  let lineCursor = 0;
  slideList.forEach((slide, slideIdx) => {
    const lines: string[] = [];
    const note = section.slideNotes?.[slideIdx]?.trim();
    if (note) lines.push(`// ${note}`);
    slide.split('\n').forEach((line, lineIdx) => {
      const marks = (section.chords ?? []).filter(c => c.slide === slideIdx && c.line === lineIdx);
      const withChords = formatLineChords(line, marks);
      const lang = section.lineLanguages?.[lineCursor] ?? '';
      lineCursor++;
      if (lang === 'translation') lines.push(`> ${withChords}`);
      else if (lang) lines.push(`>${lang}: ${withChords}`);
      else lines.push(withChords);
    });
    blocks.push(lines.join('\n'));
  });
  return blocks.join('\n\n');
}

export function toSheet(sections: Section[], arrangement: string[]): string {
  const seen = new Set<string>();
  const order = [...arrangement, ...sections.map(s => s.id).filter(id => !arrangement.includes(id))];
  return order.flatMap(id => {
    const section = sections.find(s => s.id === id);
    if (!section) return [];
    const heading = `[${sectionLabel(section)}]`;
    if (seen.has(id)) return [heading];
    seen.add(id);
    const body = formatSectionBody(section);
    return [body ? `${heading}\n${body}` : heading];
  }).join('\n\n');
}

function blocksOf(text: string): Block[] {
  const blocks: Block[] = [];
  let current: Block | null = null;
  let gap = false;
  text.replace(/\r\n?/g, '\n').split('\n').forEach((raw, i) => {
    const line = raw.trim();
    const heading = HEADING.exec(line);
    if (heading) { current = { heading: headingSpec(heading[1]), slides: [], line: i, lines: [i] }; blocks.push(current); gap = false; return; }
    if (!line) { gap = true; if (current && !current.heading) current = null; return; }
    if (!current) { current = { slides: [[]], line: i, lines: [] }; blocks.push(current); gap = false; }
    if (!current.slides.length || (gap && current.slides.at(-1)!.length)) current.slides.push([]);
    current.slides.at(-1)!.push(line);
    current.lines.push(i);
    gap = false;
  });
  return blocks;
}

function detect(blocks: Block[]): (Spec & { auto: string | null })[] {
  const text = (b: Block) => b.slides.flat().join('\n');
  const loose = blocks.map((b, i) => b.heading ? null : i).filter((i): i is number => i !== null);
  const count = (i: number) => loose.filter(j => text(blocks[j]) === text(blocks[i])).length;
  const top = loose.reduce((best, i) => count(i) > (best === -1 ? 1 : count(best)) ? i : best, -1);
  const chorus = top === -1 ? null : text(blocks[top]);
  const verses: string[] = [];
  let chorusesSoFar = 0;
  return blocks.map((b, i) => {
    if (b.heading) return { ...b.heading, auto: null };
    const t = text(b);
    const next = blocks[i + 1] && !blocks[i + 1].heading ? text(blocks[i + 1]) : null;
    let spec: Spec & { auto: string | null };
    if (t === chorus) spec = { kind: 'chorus', auto: `repeats ${count(i)} times` };
    else if (count(i) > 1 && next === chorus) spec = { kind: 'pre_chorus', auto: 'always before the chorus' };
    else if (count(i) === 1 && chorusesSoFar >= 2) spec = { kind: 'bridge', auto: 'new words after the 2nd chorus' };
    else {
      if (!verses.includes(t)) verses.push(t);
      spec = { kind: 'verse', number: verses.indexOf(t) + 1, auto: 'new words' };
    }
    if (t === chorus) chorusesSoFar++;
    return spec;
  });
}

function extractSlides(rawSlides: string[][], perSlide: number | null): {
  lyrics: string;
  chords?: ChordMark[];
  lineLanguages?: string[];
  notes?: string;
  slideNotes?: string[];
} {
  let sectionNote: string | undefined;
  const parsedSlides: { lines: { text: string; lang: string }[]; note: string }[] = [];

  for (const rawSlide of rawSlides) {
    const lines: { text: string; lang: string }[] = [];
    const blockNotes: string[] = [];
    for (const rawLine of rawSlide) {
      if (rawLine.startsWith('//')) {
        const note = rawLine.slice(2).trim();
        if (note) blockNotes.push(note);
        continue;
      }
      const langMatch = /^>([a-zA-Z]{2,8}):\s*(.+)$/.exec(rawLine);
      if (langMatch) {
        lines.push({ text: langMatch[2].trim(), lang: langMatch[1].toLowerCase() });
        continue;
      }
      if (rawLine.startsWith('>')) {
        lines.push({ text: rawLine.slice(1).trim(), lang: 'translation' });
        continue;
      }
      lines.push({ text: rawLine, lang: '' });
    }
    if (!lines.length && blockNotes.length && !parsedSlides.length) {
      sectionNote = sectionNote ? `${sectionNote}\n${blockNotes.join('\n')}` : blockNotes.join('\n');
    } else if (lines.length) {
      parsedSlides.push({ lines, note: blockNotes.join('\n') });
    }
  }

  let chunked = parsedSlides;
  if (perSlide) {
    const flat = parsedSlides.flatMap(s => s.lines);
    chunked = Array.from({ length: Math.ceil(flat.length / perSlide) }, (_, k) => ({
      lines: flat.slice(k * perSlide, k * perSlide + perSlide),
      note: k === 0 ? parsedSlides[0]?.note ?? '' : '',
    }));
  }

  const cleanSlides: string[] = [];
  const chords: ChordMark[] = [];
  const lineLanguages: string[] = [];
  const slideNotes: string[] = [];

  chunked.forEach((slide, slideIdx) => {
    const cleanLines: string[] = [];
    slide.lines.forEach((entry, lineIdx) => {
      const parsed = parseLineChords(entry.text, slideIdx, lineIdx);
      cleanLines.push(parsed.text);
      chords.push(...parsed.chords);
      lineLanguages.push(entry.lang);
    });
    cleanSlides.push(cleanLines.join('\n'));
    slideNotes.push(slide.note);
  });

  while (slideNotes.length && !slideNotes.at(-1)) slideNotes.pop();
  return {
    lyrics: cleanSlides.join('\n\n'),
    ...(chords.length ? { chords } : {}),
    ...(lineLanguages.some(Boolean) ? { lineLanguages } : {}),
    ...(sectionNote ? { notes: sectionNote } : {}),
    ...(slideNotes.length ? { slideNotes } : {}),
  };
}

export function parseSheet(text: string, previous: Section[] = [], perSlide: number | null = null): Parsed {
  const blocks = blocksOf(text);
  const specs = detect(blocks);
  const sections: Section[] = [];
  const keys: string[] = [];
  const contentKey: string[] = [];
  const reused = new Set<string>();
  const arrangement = blocks.map((block, i) => {
    const spec = specs[i];
    const words = block.slides.flat().join('\n');
    const k = block.heading || !words ? specKey(spec) : `${specKey(spec)}#${words}`;
    let at = keys.indexOf(k);
    if (at === -1 && block.heading && !words) at = keys.findIndex(x => x.startsWith(specKey(spec)));
    if (at === -1) {
      const prior = previous.find(p => !reused.has(p.id) && specKey({ kind: p.kind, number: p.number, name: p.name }) === specKey(spec));
      if (prior) reused.add(prior.id);
      const rich = extractSlides(block.slides, perSlide);
      sections.push({
        id: prior?.id ?? newId(),
        kind: spec.kind,
        ...(spec.number ? { number: spec.number } : {}),
        ...(spec.name ? { name: spec.name } : {}),
        ...(prior?.color ? { color: prior.color } : {}),
        ...(prior?.background ? { background: prior.background } : {}),
        ...rich,
      });
      keys.push(k); contentKey.push(words);
      at = sections.length - 1;
    } else if (!contentKey[at] && words) {
      const rich = extractSlides(block.slides, perSlide);
      sections[at] = { ...sections[at], ...rich };
      contentKey[at] = words;
    }
    return sections[at].id;
  });
  const found: Found[] = sections.map(section => {
    const first = arrangement.indexOf(section.id);
    return { id: section.id, code: sectionCode(section), label: sectionLabel(section), auto: specs[first]?.auto ?? null, slides: slidesOf(section).length, line: blocks[first]?.line ?? 0 };
  });
  const at = (line: number) => {
    const i = blocks.findLastIndex(b => b.line <= line);
    if (i === -1) return null;
    const b = blocks[i];
    const before = b.lines.filter(l => l <= line).length;
    let slide = 0;
    if (perSlide) slide = Math.max(0, Math.floor((before - (b.heading ? 2 : 1)) / perSlide));
    else { let seen = b.heading ? 1 : 0; for (const [k, s] of b.slides.entries()) { seen += s.length; if (before <= seen) { slide = k; break; } slide = k; } }
    return { sectionId: arrangement[i], slide };
  };
  return { sections, arrangement, found, at };
}

export function orderCodes(sections: Section[], arrangement: string[]) {
  return arrangement.map(id => sections.find(s => s.id === id)).filter((s): s is Section => !!s).map(sectionCode).join(' ');
}

export function orderFromCodes(text: string, sections: Section[]): string[] {
  return text.split(/[\s,]+/).filter(Boolean).flatMap(code => {
    const spec = headingSpec(code);
    const hit = sections.find(s => sectionCode(s).toLowerCase() === code.toLowerCase()) ?? sections.find(s => s.kind === spec.kind && (s.number ?? 1) === (spec.number ?? 1));
    return hit ? [hit.id] : [];
  });
}
