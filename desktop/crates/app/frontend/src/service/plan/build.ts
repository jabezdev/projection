import { newId, type ServiceItem, type Song } from '../../api/models.ts';
import { parseSheet } from '../../song/sheet.ts';
import { findSong } from './match.ts';
import { looksLikeReference } from './runSheet.ts';
import type { Plan, PlanItem, PlanSong } from './types.ts';

export type Row = { itemId: string; title: string; status: 'header' | 'matched' | 'new' | 'missing' | 'scripture' | 'text'; detail: string };
export type NewSong = { itemId: string; song: Song };
export type Built = { items: ServiceItem[]; rows: Row[]; newSongs: NewSong[] };
export type BuildOptions = { songs: Song[]; translation: string; references: (text: string) => string | undefined };

const HEADING = /^(?:(?:pre[- ]?)?chorus|verse|bridge|intro|outro|tag|refrain|ending|interlude)(?:\s*\d+)?\s*:?$/i;

const headerItem = (title: string): ServiceItem => ({ id: newId(), title, content: { kind: 'header' } });
const scriptureItem = (reference: string, translation: string): ServiceItem => ({ id: newId(), content: { kind: 'scripture', reference, translation } });

export const referenceCandidates = (plan: Plan) => [...new Set(plan.items.flatMap(i => i.kind === 'line' && looksLikeReference(i.title) ? [i.title] : []))];

export function lyricsToSheet(lyrics: string): string {
  return lyrics.replace(/\r\n?/g, '\n').split('\n').map(line => HEADING.test(line.trim()) && !line.trim().startsWith('[') ? `[${line.trim().replace(/:$/, '')}]` : line).join('\n');
}

function draftSong(song: PlanSong): Song {
  const parsed = parseSheet(lyricsToSheet(song.lyrics ?? ''));
  const authors = song.author ? song.author.split(/\s*(?:,|&|\band\b)\s*/i).filter(Boolean).map(name => ({ name })) : [];
  return {
    id: '', title: song.title, archived: false, tags: [], ...(song.key ? { key: song.key } : {}),
    credits: { ...(authors.length ? { authors } : {}), ...(song.copyright ? { copyright: song.copyright } : {}), ...(song.ccli ? { ccli: song.ccli } : {}) },
    current: { id: '', number: 1, sections: parsed.sections, arrangement: parsed.arrangement },
  };
}

export function buildItems(plan: Plan, { songs, translation, references }: BuildOptions): Built {
  const out: Built = { items: [], rows: [], newSongs: [] };
  const push = (item: ServiceItem, status: Row['status'], detail: string) => { out.items.push(item); out.rows.push({ itemId: item.id, title: item.title ?? detail, status, detail }); };
  const text = (title: string, notes?: string): ServiceItem => ({ id: newId(), title, ...(notes ? { notes } : {}), content: { kind: 'text', steps: [] } });
  const song = (entry: PlanSong) => {
    const found = findSong(songs, entry.title, entry.ccli);
    if (found) return push({ id: newId(), content: { kind: 'song', songId: found.id, ...(entry.key && entry.key !== found.key ? { key: entry.key } : {}) } }, 'matched', found.title);
    if (entry.lyrics?.trim()) {
      const item: ServiceItem = { id: newId(), content: { kind: 'song', songId: '' } };
      out.newSongs.push({ itemId: item.id, song: draftSong(entry) });
      return push(item, 'new', `${entry.title} (added to the library with its lyrics)`);
    }
    push(text(entry.title, 'This song is not in the library yet. Add it, then replace this item.'), 'missing', `${entry.title} (not in the library: placeholder)`);
  };
  const one = (entry: PlanItem) => {
    if (entry.kind === 'header') return push(headerItem(entry.title), 'header', entry.title);
    if (entry.kind === 'song') return song(entry);
    if (entry.kind === 'scripture') return push(scriptureItem(references(entry.reference) ?? entry.reference, translation), 'scripture', entry.reference);
    if (entry.kind === 'text') return push(text(entry.title, entry.notes), 'text', 'Text item');
    const reference = looksLikeReference(entry.title) ? references(entry.title) : undefined;
    if (reference) return push(scriptureItem(reference, translation), 'scripture', reference);
    if (findSong(songs, entry.title)) return song({ title: entry.title, key: entry.key });
    push(text(entry.title), 'text', 'Text item');
  };
  plan.items.forEach(one);
  return out;
}
