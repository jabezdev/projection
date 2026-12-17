import type { Service } from '../../api/models';
import { tagsOf, usesOf, type Entry } from './entries';

export type Group = 'library' | 'smart' | 'songbooks' | 'collections';
export type View = { id: string; label: string; group: Group; test: (entry: Entry) => boolean };

const DAY = 86_400_000;

export function buildViews(entries: Entry[], services: Service[], missing: Set<string>, now = Date.now()): View[] {
  const lastUse = new Map(entries.map(entry => [entry, Math.max(-Infinity, ...usesOf(entry, services).map(s => s.scheduledAtMs))]));
  const kind = (k: string) => (entry: Entry) => entry.kind === 'media' && entry.media.kind === k;
  const tags = [...new Set(entries.flatMap(tagsOf))].sort((a, b) => a.localeCompare(b));
  const books = [...new Set(entries.flatMap(entry => entry.kind === 'song' && entry.song.credits.songbook ? [entry.song.credits.songbook] : []))].sort((a, b) => a.localeCompare(b));
  return [
    { id: 'all', label: 'All', group: 'library', test: () => true },
    { id: 'songs', label: 'Songs', group: 'library', test: entry => entry.kind === 'song' },
    { id: 'videos', label: 'Videos', group: 'library', test: kind('video') },
    { id: 'images', label: 'Images', group: 'library', test: kind('image') },
    { id: 'audio', label: 'Audio', group: 'library', test: kind('audio') },
    { id: 'recent', label: 'Recently used', group: 'smart', test: entry => (lastUse.get(entry) ?? -Infinity) >= now - 90 * DAY },
    { id: 'stale', label: 'Not used in 6 months', group: 'smart', test: entry => (lastUse.get(entry) ?? -Infinity) < now - 182 * DAY },
    { id: 'missing', label: 'Missing files', group: 'smart', test: entry => entry.kind === 'media' && !!entry.media.path && missing.has(entry.media.path) },
    ...books.map(book => ({ id: `book:${book}`, label: book, group: 'songbooks' as const, test: (entry: Entry) => entry.kind === 'song' && entry.song.credits.songbook === book })),
    ...tags.map(tag => ({ id: `tag:${tag}`, label: tag, group: 'collections' as const, test: (entry: Entry) => tagsOf(entry).includes(tag) })),
  ];
}
