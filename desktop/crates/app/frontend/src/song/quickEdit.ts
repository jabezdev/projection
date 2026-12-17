import type { Entry, SectionPatch, Song, SongItem, SongVersion } from '../api/models';
import { applyPatch, entriesOf, isEmptyPatch, splitSlides } from './song.ts';

export const tidySlide = (text: string) => text.replace(/\r\n?/g, '\n').split('\n').map(line => line.trim()).filter(Boolean).join('\n');

export function replaceSlide(lyrics: string, index: number, text: string): string {
  const parts = splitSlides(lyrics);
  parts[index] = tidySlide(text);
  return parts.filter(Boolean).join('\n\n');
}

function liveEntries(item: SongItem, version: SongVersion): Entry[] {
  return entriesOf(item, version).filter(entry => !(entry.sectionId && !version.sections.some(s => s.id === entry.sectionId) && isEmptyPatch(entry.variation)));
}

export function editServiceSlide(item: SongItem, version: SongVersion, at: number, slide: number, text: string): SongItem | null {
  const entry = liveEntries(item, version)[at];
  if (!entry || !tidySlide(text)) return null;
  const base = version.sections.find(s => s.id === entry.sectionId);
  const lyrics = replaceSlide(applyPatch(entry.id, entry.variation, base).lyrics, slide, text);
  const variation: SectionPatch = { ...entry.variation, lyrics };
  if (base && lyrics === base.lyrics) delete variation.lyrics;
  const entries = entriesOf(item, version).map((e): Entry => e.id === entry.id ? { id: e.id, ...(e.sectionId ? { sectionId: e.sectionId } : {}), ...(isEmptyPatch(variation) ? {} : { variation }) } : e);
  const plain = entries.length === version.arrangement.length && entries.every((e, i) => e.sectionId === version.arrangement[i] && isEmptyPatch(e.variation));
  return { ...item, arrangement: plain ? undefined : entries };
}

export function libraryTarget(item: SongItem, version: SongVersion, at: number): string | null {
  const entry = liveEntries(item, version)[at];
  return entry?.sectionId && entry.variation?.lyrics === undefined ? entry.sectionId : null;
}

export function editLibrarySlide(song: Song, sectionId: string, slide: number, text: string): Song | null {
  if (!tidySlide(text)) return null;
  const sections = song.current.sections.map(s => s.id === sectionId ? { ...s, lyrics: replaceSlide(s.lyrics, slide, text) } : s);
  return { ...song, current: { ...song.current, sections } };
}
