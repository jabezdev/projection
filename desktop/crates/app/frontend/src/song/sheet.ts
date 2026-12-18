import { newId, type Section, type SectionKind } from '../api/models.ts';
import { sectionCode, sectionLabel, slides as slidesOf } from './song.ts';
import { t } from '../i18n/translate.ts';

export type Found = { id: string; code: string; label: string; auto: string | null; slides: number; line: number };
export type Parsed = { sections: Section[]; arrangement: string[]; found: Found[]; at: (line: number) => { sectionId: string; slide: number } | null };
type Spec = { kind: SectionKind; number?: number; name?: string };
type Block = { heading?: Spec; slides: string[][]; line: number; lines: number[] };

const HEADING = /^\s*\[(.+?)\]\s*$/;
const aliases: [RegExp, SectionKind][] = [
  [/^(pre[- ]?chorus|pc)$/, 'pre_chorus'], [/^(verse|v)$/, 'verse'], [/^(chorus|c|refrain)$/, 'chorus'], [/^(bridge|b|br)$/, 'bridge'],
  [/^(intro|i)$/, 'intro'], [/^(outro|o|ending)$/, 'outro'], [/^(tag|t)$/, 'tag'],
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

export function toSheet(sections: Section[], arrangement: string[]): string {
  const seen = new Set<string>();
  const order = [...arrangement, ...sections.map(s => s.id).filter(id => !arrangement.includes(id))];
  return order.flatMap(id => {
    const section = sections.find(s => s.id === id);
    if (!section) return [];
    const heading = `[${sectionLabel(section)}]`;
    if (seen.has(id)) return [heading];
    seen.add(id);
    return [`${heading}\n${slidesOf(section).join('\n\n')}`];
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
    const body = text(b);
    const next = blocks[i + 1] && !blocks[i + 1].heading ? text(blocks[i + 1]) : null;
    let spec: Spec & { auto: string | null };
    if (body === chorus) spec = { kind: 'chorus', auto: t("repeats {n} times", { n: count(i) }) };
    else if (count(i) > 1 && next === chorus) spec = { kind: 'pre_chorus', auto: t("always before the chorus") };
    else if (count(i) === 1 && chorusesSoFar >= 2) spec = { kind: 'bridge', auto: t("new words after the 2nd chorus") };
    else {
      if (!verses.includes(body)) verses.push(body);
      spec = { kind: 'verse', number: verses.indexOf(body) + 1, auto: t("new words") };
    }
    if (body === chorus) chorusesSoFar++;
    return spec;
  });
}

function rechunk(slides: string[][], perSlide: number | null): string[] {
  if (!perSlide) return slides.map(s => s.join('\n')).filter(Boolean);
  const lines = slides.flat();
  return Array.from({ length: Math.ceil(lines.length / perSlide) }, (_, k) => lines.slice(k * perSlide, k * perSlide + perSlide).join('\n'));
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
      sections.push({ id: prior?.id ?? newId(), kind: spec.kind, ...(spec.number ? { number: spec.number } : {}), ...(spec.name ? { name: spec.name } : {}), ...(prior?.color ? { color: prior.color } : {}), lyrics: rechunk(block.slides, perSlide).join('\n\n') });
      keys.push(k); contentKey.push(words);
      at = sections.length - 1;
    } else if (!contentKey[at] && words) {
      sections[at] = { ...sections[at], lyrics: rechunk(block.slides, perSlide).join('\n\n') };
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
