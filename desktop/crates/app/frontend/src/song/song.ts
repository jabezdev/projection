import type { Entry, Section, SectionKind, SectionPatch, SessionItem, Song, SongItem, SongVersion } from '../api/models.ts';
import { stripChords } from './chords.ts';

export const splitSlides = (lyrics: string) => lyrics.replace(/\r\n?/g, '\n').split(/\n[ \t]*\n(?:[ \t]*\n)*/).map(slide => slide.split('\n').map(line => line.trim()).join('\n').trim()).filter(Boolean);
export const sectionKinds: { kind: SectionKind; label: string }[] = [
  { kind: 'verse', label: 'Verse' }, { kind: 'pre_chorus', label: 'Pre-chorus' }, { kind: 'chorus', label: 'Chorus' }, { kind: 'bridge', label: 'Bridge' },
  { kind: 'intro', label: 'Intro' }, { kind: 'outro', label: 'Outro' }, { kind: 'tag', label: 'Tag' }, { kind: 'other', label: 'Other' },
];
const colors: Record<SectionKind, string> = { verse: '#4f91e8', chorus: '#e76774', pre_chorus: '#efa34a', bridge: '#aa84df', intro: '#50c6d6', outro: '#ddbd53', tag: '#79c56b', other: '#a3a8b2' };
const prefixes: Record<SectionKind, string> = { verse: 'V', pre_chorus: 'PC', chorus: 'C', bridge: 'BR', intro: 'I', outro: 'O', tag: 'T', other: '' };
export const kindColor = (kind: SectionKind) => colors[kind];
export const sectionColor = (section: Section) => section.color || colors[section.kind];
export const verseCode = (caption?: string) => caption?.match(/(\d+(?::\d+)?) \(/)?.[1];
export const sectionCode = (section: Section) => `${section.kind === 'other' ? (verseCode(section.name) || section.name?.trim()[0]?.toUpperCase() || 'P') : prefixes[section.kind]}${section.number ?? ''}`;
export const sectionLabel = (section: Section) => section.kind === 'other' ? (section.name?.trim() || 'Part') : `${sectionKinds.find(k => k.kind === section.kind)?.label}${section.number != null ? ` ${section.number}` : ''}${section.name ? ` (${section.name})` : ''}`;
export const slides = (section: Section) => splitSlides(stripChords(section.lyrics));

export function slideLineLanguages(section: Section): string[][] {
  const list = slides(section);
  if (!section.lineLanguages?.length) return list.map(() => []);
  let cursor = 0;
  return list.map(slide => {
    const count = slide.split('\n').length;
    const langs = Array.from({ length: count }, (_, i) => section.lineLanguages?.[cursor + i] ?? '');
    cursor += count;
    return langs.some(Boolean) ? langs : [];
  });
}

export function expandAutoChorus(sections: Section[], arrangement: string[]): string[] {
  const chorus = sections.find(s => s.kind === 'chorus');
  if (!chorus) return [...arrangement];
  const out: string[] = [];
  for (let i = 0; i < arrangement.length; i++) {
    const id = arrangement[i];
    out.push(id);
    const sec = sections.find(s => s.id === id);
    if (sec?.kind === 'verse' && arrangement[i + 1] !== chorus.id) out.push(chorus.id);
  }
  return out;
}

export function effectiveArrangement(version: SongVersion, arrangementId?: string): string[] {
  const base = arrangementId ? version.arrangements?.find(a => a.id === arrangementId)?.sections ?? version.arrangement : version.arrangement;
  return version.autoChorus ? expandAutoChorus(version.sections, base) : [...base];
}

export type SongDraft = { sections: Section[]; arrangement: string[]; background?: string };
export const emptyDraft = (): SongDraft => ({ sections: [], arrangement: [] });
export const emptySong = (): Song => ({ id: '', title: '', archived: false, credits: {}, tags: [], current: { id: '', number: 1, sections: [], arrangement: [] } });

export function arranged(draft: SongDraft): Section[] {
  return draft.arrangement.flatMap(id => draft.sections.filter(section => section.id === id).slice(0, 1));
}
export const draftSteps = (draft: SongDraft) => arranged(draft).flatMap(slides);

export function moveArrangement(arrangement: string[], from: number, destination: number) {
  if (from < 0 || from >= arrangement.length) return arrangement;
  const next = [...arrangement];
  const [id] = next.splice(from, 1);
  next.splice(Math.max(0, Math.min(next.length, destination - (from < destination ? 1 : 0))), 0, id);
  return next;
}

export function slideAtCaret(lyrics: string, caret: number) {
  const separator = /\n[ \t]*\n(?:[ \t]*\n)*/g;
  let index = 0;
  for (let match = separator.exec(lyrics); match; match = separator.exec(lyrics)) {
    const end = match.index + match[0].length;
    if (end > caret) break;
    if (/\S/.test(lyrics.slice(0, match.index)) && /\S/.test(lyrics.slice(end))) index++;
  }
  return Math.max(0, Math.min(index, splitSlides(lyrics).length - 1));
}

const isEmpty = (patch?: SectionPatch) => !patch || Object.values(patch).every(v => v === undefined);
export function applyPatch(id: string, patch: SectionPatch | undefined, base?: Section): Section {
  return {
    id,
    kind: patch?.kind ?? base?.kind ?? 'other',
    number: patch?.number ?? base?.number,
    name: patch?.name ?? base?.name,
    color: patch?.color ?? base?.color,
    lyrics: patch?.lyrics ?? base?.lyrics ?? '',
    ...(patch?.chords ?? base?.chords ? { chords: patch?.chords ?? base?.chords } : {}),
    ...(patch?.lineLanguages ?? base?.lineLanguages ? { lineLanguages: patch?.lineLanguages ?? base?.lineLanguages } : {}),
    ...(patch?.notes ?? base?.notes ? { notes: patch?.notes ?? base?.notes } : {}),
    ...(patch?.slideNotes ?? base?.slideNotes ? { slideNotes: patch?.slideNotes ?? base?.slideNotes } : {}),
    ...(patch?.background ?? base?.background ? { background: patch?.background ?? base?.background } : {}),
  };
}

export function resolveSong(item: SongItem, version: SongVersion): Section[] {
  const find = (id?: string) => id ? version.sections.find(s => s.id === id) : undefined;
  if (!item.arrangement) return effectiveArrangement(version, item.arrangementId).flatMap(id => { const s = find(id); return s ? [s] : []; });
  return item.arrangement.flatMap(entry => {
    const base = find(entry.sectionId);
    if (entry.sectionId && !base && isEmpty(entry.variation)) return [];
    return [applyPatch(entry.id, entry.variation, base)];
  });
}

export function entriesOf(item: SongItem, version: SongVersion): Entry[] {
  return item.arrangement ?? effectiveArrangement(version, item.arrangementId).map((sectionId, index) => ({ id: `e${index}-${sectionId}`, sectionId }));
}

export function serviceDraft(item: SongItem, version: SongVersion): SongDraft {
  const entries = entriesOf(item, version);
  const sections = version.sections.map(base => {
    const varied = entries.find(e => e.sectionId === base.id && !isEmpty(e.variation));
    return varied ? applyPatch(base.id, varied.variation, base) : base;
  });
  const own = entries.filter(e => !e.sectionId).map(e => applyPatch(e.id, e.variation));
  return { sections: [...sections, ...own], arrangement: entries.map(e => e.sectionId ?? e.id) };
}

function diff(section: Section, base: Section): SectionPatch {
  const patch: SectionPatch = {};
  for (const key of ['kind', 'number', 'name', 'color', 'lyrics', 'notes', 'background'] as const) if (section[key] !== base[key]) (patch as Record<string, unknown>)[key] = section[key];
  for (const key of ['chords', 'lineLanguages', 'slideNotes'] as const) if (JSON.stringify(section[key] ?? []) !== JSON.stringify(base[key] ?? [])) (patch as Record<string, unknown>)[key] = section[key];
  return patch;
}

export function fromServiceDraft(draft: SongDraft, version: SongVersion, arrangementId?: string): Entry[] | undefined {
  const entries = draft.arrangement.flatMap((id, index): Entry[] => {
    const section = draft.sections.find(s => s.id === id);
    if (!section) return [];
    const base = version.sections.find(s => s.id === id);
    if (!base) return [{
      id: draft.arrangement.indexOf(id) === index ? id : `${id}-${index}`,
      variation: {
        kind: section.kind, number: section.number, name: section.name, color: section.color, lyrics: section.lyrics,
        ...(section.chords?.length ? { chords: section.chords } : {}),
        ...(section.lineLanguages?.length ? { lineLanguages: section.lineLanguages } : {}),
        ...(section.notes ? { notes: section.notes } : {}),
        ...(section.slideNotes?.length ? { slideNotes: section.slideNotes } : {}),
        ...(section.background ? { background: section.background } : {}),
      },
    }];
    const patch = diff(section, base);
    return [{ id: `e${index}-${id}`, sectionId: id, ...(isEmpty(patch) ? {} : { variation: patch }) }];
  });
  const baseOrder = effectiveArrangement(version, arrangementId);
  const plain = entries.every(e => e.sectionId && !e.variation) && entries.length === baseOrder.length && entries.every((e, i) => e.sectionId === baseOrder[i]);
  return plain ? undefined : entries;
}

export type Occurrence = { key: string; section: Section; lines: string[]; start: number; codeOverride?: string };
export const SCRIPTURE_COLOR = '#c9a24a';
export function occurrences(item: SessionItem): Occurrence[] {
  if (item.kind.kind !== 'text') return [];
  const captions = item.kind.data.captions;
  if (!item.song && captions?.length) {
    const steps = item.kind.data.steps;
    const runs: Occurrence[] = [];
    steps.forEach((line, index) => {
      const caption = captions[index] ?? '';
      const last = runs.at(-1);
      if (last && last.section.name === caption) last.lines.push(line);
      else runs.push({ key: `${item.id}-${index}`, section: { id: `${item.id}-${index}`, kind: 'other', name: caption, color: SCRIPTURE_COLOR, lyrics: '' }, lines: [line], start: index });
    });
    return runs;
  }
  const song = item.song;
  if (!song) {
    return [{ key: 'text-0', section: { id: 'text', kind: 'other', name: 'Text', lyrics: item.kind.data.steps.join('\n\n') }, lines: item.kind.data.steps, start: 0 }];
  }
  const steps = item.kind.data.steps;
  const out: Occurrence[] = [];
  let offset = 0;
  if (song.has_title_slide) {
    out.push({ key: `${item.id}-title`, section: { id: `${item.id}-title`, kind: 'other', name: 'Title', color: '#7d9baf', lyrics: steps[0] ?? song.title ?? '', notes: song.notes }, lines: [steps[0] ?? song.title ?? ''], start: 0, codeOverride: 'TTL' });
    offset = 1;
  }
  song.sections.forEach((section, index) => {
    const lines = slides(section);
    out.push({ key: `${section.id}-${index}`, section, lines, start: offset });
    offset += lines.length;
  });
  if (song.has_end_slide) {
    const text = steps[offset]?.trim() || '(End of song)';
    out.push({ key: `${item.id}-end`, section: { id: `${item.id}-end`, kind: 'other', name: 'End', color: '#7d9baf', lyrics: text }, lines: [text], start: offset, codeOverride: 'END' });
  }
  return out;
}
