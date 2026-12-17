import type { Song } from '../api/models';
import { parseSheet } from '../song/sheet.ts';
import { emptySong } from '../song/song.ts';
import { capitalize, defaultTidy } from '../song/capitalize.ts';

export type OnlineSong = { id: number; title: string; artist: string; lyrics: string };

export function tidyOnline(lyrics: string): string {
  return lyrics.replace(/\r\n?/g, '\n').split('\n').map(line => line.trim()).join('\n').replace(/\n{3,}/g, '\n\n').trim();
}

export function songFromOnline(found: OnlineSong): Song {
  const parsed = parseSheet(capitalize(tidyOnline(found.lyrics), { ...defaultTidy, names: [] }));
  const base = emptySong();
  return { ...base, title: found.title, tags: ['online'], current: { ...base.current, sections: parsed.sections, arrangement: parsed.arrangement } };
}
