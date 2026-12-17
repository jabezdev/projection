import type { MediaFile, Song } from '../api/models';
import { indexFor } from './find/index.ts';
import { runQuery, type Hit } from './find/query.ts';

export type { Hit };
export type SearchResult = { kind: 'song'; song: Song; hit?: Hit } | { kind: 'media'; media: MediaFile };

export const fileName = (path: string) => path.split(/[\\/]/).pop() || path;

export function searchLibrary(query: string, songs: Song[], media: MediaFile[], limit = 30): SearchResult[] {
  const scored = runQuery(query, indexFor(songs, media));
  scored.sort((a, b) => b.score - a.score || a.doc.title.localeCompare(b.doc.title));
  return scored.slice(0, limit).map(({ doc, hit }): SearchResult => doc.song ? { kind: 'song', song: doc.song, ...(hit ? { hit } : {}) } : { kind: 'media', media: doc.media! });
}
