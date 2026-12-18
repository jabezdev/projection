import type { Song } from '../../api/models.ts';

export const normalize = (text: string) => text.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, ' ').trim();

const MIN_CONTAINED = 4;

export function findSong(songs: Song[], title: string, ccli?: string): Song | undefined {
  const live = songs.filter(song => !song.archived);
  const code = ccli?.replace(/\D/g, '');
  if (code) {
    const same = live.find(song => song.credits.ccli?.replace(/\D/g, '') === code);
    if (same) return same;
  }
  const wanted = normalize(title);
  if (!wanted) return undefined;
  const exact = live.find(song => normalize(song.title) === wanted);
  if (exact) return exact;
  const padded = ` ${wanted} `;
  const inside = live.filter(song => { const own = normalize(song.title); return own.length >= MIN_CONTAINED && padded.includes(` ${own} `); });
  const around = live.filter(song => { const own = ` ${normalize(song.title)} `; return wanted.length >= MIN_CONTAINED && own.includes(padded); });
  const pool = inside.length ? inside : around;
  return pool.sort((a, b) => b.title.length - a.title.length)[0];
}
