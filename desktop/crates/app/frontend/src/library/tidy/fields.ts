import type { Song } from '../../api/models';
import { authorsText, optional, parseAuthors, parseTags, tagsText } from '../../song/credits.ts';

export type FieldId = 'title' | 'alternateTitle' | 'authors' | 'copyright' | 'ccli' | 'publisher' | 'year' | 'songbook' | 'number' | 'key' | 'tempo' | 'tags';
export type Field = { id: FieldId; label: string; narrow?: boolean; get: (song: Song) => string; set: (song: Song, value: string) => Song };

const credit = (song: Song, patch: Partial<Song['credits']>): Song => ({ ...song, credits: { ...song.credits, ...patch } });
const whole = (value: string) => { const n = Number(value); return value.trim() && Number.isInteger(n) && n > 0 ? n : undefined; };

export const fields: Field[] = [
  { id: 'title', label: 'Title', get: s => s.title, set: (s, v) => ({ ...s, title: v.trim() || s.title }) },
  { id: 'songbook', label: 'Songbook', get: s => s.credits.songbook ?? '', set: (s, v) => credit(s, { songbook: optional(v) }) },
  { id: 'number', label: 'Number', narrow: true, get: s => s.credits.number ?? '', set: (s, v) => credit(s, { number: optional(v) }) },
  { id: 'authors', label: 'Authors', get: s => authorsText(s.credits.authors), set: (s, v) => credit(s, { authors: parseAuthors(v).length ? parseAuthors(v) : undefined }) },
  { id: 'copyright', label: 'Copyright', get: s => s.credits.copyright ?? '', set: (s, v) => credit(s, { copyright: optional(v) }) },
  { id: 'ccli', label: 'CCLI', narrow: true, get: s => s.credits.ccli ?? '', set: (s, v) => credit(s, { ccli: optional(v) }) },
  { id: 'publisher', label: 'Publisher', get: s => s.credits.publisher ?? '', set: (s, v) => credit(s, { publisher: optional(v) }) },
  { id: 'year', label: 'Year', narrow: true, get: s => s.credits.year?.toString() ?? '', set: (s, v) => credit(s, { year: whole(v) }) },
  { id: 'key', label: 'Key', narrow: true, get: s => s.key ?? '', set: (s, v) => ({ ...s, key: optional(v) }) },
  { id: 'tempo', label: 'Tempo', narrow: true, get: s => s.credits.tempo?.toString() ?? '', set: (s, v) => credit(s, { tempo: whole(v) }) },
  { id: 'alternateTitle', label: 'Also known as', get: s => s.credits.alternateTitle ?? '', set: (s, v) => credit(s, { alternateTitle: optional(v) }) },
  { id: 'tags', label: 'Tags', get: s => tagsText(s.tags), set: (s, v) => ({ ...s, tags: parseTags(v) }) },
];

export const fieldById = (id: FieldId) => fields.find(f => f.id === id)!;

export type Edits = Map<string, Song>;

export function setField(edits: Edits, original: Song, id: FieldId, value: string): Edits {
  const next = new Map(edits);
  const edited = fieldById(id).set(next.get(original.id) ?? original, value);
  if (JSON.stringify(edited) === JSON.stringify(original)) next.delete(original.id);
  else next.set(original.id, edited);
  return next;
}

export function findReplace(songs: Song[], edits: Edits, id: FieldId, find: string, replace: string): Edits {
  if (!find) return edits;
  const field = fieldById(id);
  const pattern = new RegExp(find.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'gi');
  let next = edits;
  for (const song of songs) {
    const current = field.get(edits.get(song.id) ?? song);
    const changed = current.replace(pattern, () => replace);
    if (changed !== current) next = setField(next, song, id, changed);
  }
  return next;
}

export function fillSelected(songs: Song[], edits: Edits, selected: Set<string>, id: FieldId, value: string): Edits {
  return songs.filter(song => selected.has(song.id)).reduce((acc, song) => setField(acc, song, id, value), edits);
}

export function numberSelected(songs: Song[], edits: Edits, selected: Set<string>, start: number): Edits {
  let n = start;
  return songs.filter(song => selected.has(song.id)).reduce((acc, song) => setField(acc, song, 'number', String(n++)), edits);
}
