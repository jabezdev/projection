import type { Song } from '../../api/models';
import { fold, wordsOf } from '../find/fold.ts';
import { slides } from '../../song/song.ts';

export type DuplicateGroup = { songs: Song[] };

const lyricsOf = (song: Song) => song.current.sections.flatMap(section => slides(section)).join(' ');

function similarity(a: Set<string>, b: Set<string>) {
  if (!a.size || !b.size) return 0;
  let shared = 0;
  for (const word of a) if (b.has(word)) shared++;
  return shared / (a.size + b.size - shared);
}

export function findDuplicates(songs: Song[]): DuplicateGroup[] {
  const info = songs.map(song => { const words = wordsOf(lyricsOf(song)); return { song, title: fold(song.title), words: new Set(words), opening: words.slice(0, 6).join(' ') }; });
  const parent = info.map((_, i) => i);
  const root = (i: number): number => parent[i] === i ? i : (parent[i] = root(parent[i]));
  const join = (a: number, b: number) => { parent[root(a)] = root(b); };
  const block = (key: (i: number) => string) => {
    const seen = new Map<string, number[]>();
    info.forEach((_, i) => { const k = key(i); if (k) seen.set(k, [...(seen.get(k) ?? []), i]); });
    for (const group of seen.values()) for (let x = 0; x < group.length; x++) for (let y = x + 1; y < group.length; y++) {
      const a = info[group[x]], b = info[group[y]];
      const empty = !a.words.size && !b.words.size;
      if (empty ? a.title === b.title : similarity(a.words, b.words) >= (a.title === b.title ? 0.5 : 0.75)) join(group[x], group[y]);
    }
  };
  block(i => info[i].title);
  block(i => info[i].words.size >= 6 ? info[i].opening : '');
  const groups = new Map<number, Song[]>();
  info.forEach((entry, i) => groups.set(root(i), [...(groups.get(root(i)) ?? []), entry.song]));
  return [...groups.values()].filter(group => group.length > 1).map(group => ({ songs: group })).sort((a, b) => a.songs[0].title.localeCompare(b.songs[0].title));
}

export function merge(keep: Song, others: Song[]): { keeper: Song; archived: Song[] } {
  const credits = { ...keep.credits };
  for (const other of others) for (const [key, value] of Object.entries(other.credits)) if (credits[key as keyof typeof credits] === undefined) (credits as Record<string, unknown>)[key] = value;
  const tags = [...new Set([...keep.tags, ...others.flatMap(o => o.tags)])];
  const keeper: Song = { ...keep, credits, tags, key: keep.key ?? others.find(o => o.key)?.key };
  return { keeper, archived: others.map(o => ({ ...o, archived: true })) };
}
