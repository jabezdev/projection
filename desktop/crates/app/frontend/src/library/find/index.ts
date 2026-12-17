import type { MediaFile, Song } from '../../api/models';
import { slides } from '../../song/song.ts';
import { compact, fold, wordsOf } from './fold.ts';

export type Unit = { sectionId: string; slide: number; lines: string[]; folded: string; words: Set<string> };
export type Doc = { song?: Song; media?: MediaFile; title: string; titleFolded: string; titleWords: string[]; extraWords: string[]; codes: string[]; units: Unit[] };
export type Posting = { title: number[]; extra: number[]; lyric: number[] };
export type Index = { docs: Doc[]; vocab: Map<string, Posting> };

const fileName = (path: string) => path.split(/[\\/]/).pop() || path;

export function codesOf(song: Song): string[] {
  const number = song.credits.number ? compact(song.credits.number) : '';
  if (!number) return [];
  const bookWords = wordsOf(song.credits.songbook ?? '');
  const initials = bookWords.length > 1 ? bookWords.map(word => word[0]).join('') : '';
  return [number, ...(bookWords.length ? [bookWords.join('') + number] : []), ...(initials ? [initials + number] : [])];
}

function songDoc(song: Song): Doc {
  const credits = song.credits;
  const extra = [song.title === credits.alternateTitle ? '' : credits.alternateTitle ?? '', ...(credits.authors ?? []).map(a => a.name), ...song.tags, credits.songbook ?? '', credits.number ?? '', credits.publisher ?? ''];
  const units = song.current.sections.flatMap(section => slides(section).map((text, slide): Unit => {
    const lines = text.split('\n');
    return { sectionId: section.id, slide, lines, folded: fold(text), words: new Set(wordsOf(text)) };
  }));
  const codes = codesOf(song);
  return { song, title: song.title, titleFolded: fold(song.title), titleWords: wordsOf(song.title), extraWords: [...wordsOf(extra.join(' ')), ...codes], codes, units };
}

function mediaDoc(media: MediaFile): Doc {
  return { media, title: media.title, titleFolded: fold(media.title), titleWords: wordsOf(media.title), extraWords: wordsOf(`${fileName(media.path ?? '')} ${(media.tags ?? []).join(' ')}`), codes: [], units: [] };
}

export function buildIndex(songs: Song[], media: MediaFile[]): Index {
  const docs = [...songs.map(songDoc), ...media.map(mediaDoc)];
  const vocab = new Map<string, Posting>();
  const add = (word: string, field: keyof Posting, doc: number) => {
    let posting = vocab.get(word);
    if (!posting) vocab.set(word, posting = { title: [], extra: [], lyric: [] });
    const list = posting[field];
    if (list[list.length - 1] !== doc) list.push(doc);
  };
  docs.forEach((doc, i) => {
    doc.titleWords.forEach(word => add(word, 'title', i));
    doc.extraWords.forEach(word => add(word, 'extra', i));
    doc.units.forEach(unit => unit.words.forEach(word => add(word, 'lyric', i)));
  });
  return { docs, vocab };
}

let cached: { songs: Song[]; media: MediaFile[]; index: Index } | null = null;
export function indexFor(songs: Song[], media: MediaFile[]): Index {
  if (!cached || cached.songs !== songs || cached.media !== media) cached = { songs, media, index: buildIndex(songs, media) };
  return cached.index;
}
