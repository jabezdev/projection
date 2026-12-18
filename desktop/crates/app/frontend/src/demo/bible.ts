import books from '../../../../../fixtures/bible-books.json';
import type { BibleBookmark, BibleHit, BibleInfo, BibleLookup, BibleSearchResults, BibleSearchScope, BookOutline, Passage, PassageSlide, SessionItem, SteppedPassage, VerseStep } from '../api/models';

const DEMO_RECENTS: BibleBookmark[] = [];
const DEMO_FAVOURITES: BibleBookmark[] = [];
const DEMO_FAV_BIBLES: string[] = [];
const bmKey = (ref: string, tr: string, par?: string | null) => `${ref.trim().toLowerCase()}|${tr.trim().toLowerCase()}|${(par ?? '').trim().toLowerCase()}`;

const BIBLES: BibleInfo[] = [
  { id: 'kjv', name: 'King James Version', abbreviation: 'KJV', language: 'en', bundled: true, versification: 'english' },
  { id: 'adb1905', name: 'Ang Dating Biblia (1905)', abbreviation: 'ADB1905', language: 'tl', bundled: true, versification: 'english' },
];

const KNOWN: Record<string, string> = {
  'kjv 42 3 16': 'For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life.',
  'kjv 42 3 17': 'For God sent not his Son into the world to condemn the world; but that the world through him might be saved.',
  'adb1905 42 3 16': "Sapagka't gayon na lamang ang pagsinta ng Dios sa sanglibutan, na ibinigay niya ang kaniyang bugtong na Anak, upang ang sinomang sa kaniya'y sumampalataya ay huwag mapahamak, kundi magkaroon ng buhay na walang hanggan.",
  'adb1905 42 3 17': "Sapagka't hindi sinugo ng Dios ang Anak sa sanglibutan upang hatulan ang sanglibutan; kundi upang ang sanglibutan ay maligtas sa pamamagitan niya.",
  'kjv 18 23 1': 'The LORD is my shepherd; I shall not want.',
  'kjv 18 23 2': 'He maketh me to lie down in green pastures: he leadeth me beside the still waters.',
  'adb1905 18 23 1': 'Ang Panginoon ay aking pastor; hindi ako mangangailangan.',
  'adb1905 18 23 2': 'Kaniyang pinahihiga ako sa sariwang pastulan: inaakay niya ako sa siping ng mga tubig na pahingahan.',
  'kjv 22 40 31': 'But they that wait upon the LORD shall renew their strength; they shall mount up with wings as eagles; they shall run, and not be weary; and they shall walk, and not faint.',
};

const versesIn = (book: number, chapter: number) => book === 18 && chapter === 23 ? 6 : book === 42 && chapter === 3 ? 36 : 20 + ((book * 7 + chapter * 3) % 17);
const nameOf = (book: number, id: string) => id === 'adb1905' ? books[book].tl : books[book].en;
const textOf = (id: string, book: number, chapter: number, verse: number) => KNOWN[`${id} ${book} ${chapter} ${verse}`] ?? `${nameOf(book, id)} ${chapter}:${verse} in the browser demo (${id.toUpperCase()}).`;
const fold = (text: string) => text.toLowerCase().replace(/\./g, '').replace(/\s+/g, ' ').trim();

function findBook(text: string) {
  const t = fold(text);
  return books.findIndex(b => [b.en, b.tl, b.osis, b.code, ...b.aliases].some(n => fold(n) === t || fold(n).startsWith(t) && t.length > 2));
}

function places(reference: string) {
  const found: { book: number; chapter: number; verse: number }[] = [];
  let book = -1;
  for (const segment of reference.split(';').map(s => s.trim()).filter(Boolean)) {
    const match = segment.match(/^(\d?\s*[^\d:]+?)?\s*([\d:,\s\-–]+)$/);
    if (!match) return null;
    if (match[1]) book = findBook(match[1]);
    if (book < 0) return null;
    let chapter = 1;
    for (const part of match[2].split(',').map(p => p.trim()).filter(Boolean)) {
      const [start, end] = part.split(/[-–]/);
      const [c, v] = start.includes(':') ? start.split(':').map(Number) : [chapter, Number(start)];
      chapter = c;
      const last = end ? Number(end.split(':').at(-1)) : v;
      for (let verse = v; verse <= Math.min(last, versesIn(book, chapter)); verse++) found.push({ book, chapter, verse });
    }
  }
  return found;
}

function demoPassage(reference: string, translation: string, parallel?: string | null): Passage {
  const found = places(reference);
  if (!found?.length) return { title: reference, warning: 'Type a reference like John 3:16-17.', slides: [] };
  const names = [translation, parallel].filter(Boolean).map(id => BIBLES.find(b => b.id === id)?.abbreviation ?? String(id).toUpperCase()).join(', ');
  const slides: PassageSlide[] = found.map(p => ({ ...p, text: textOf(translation, p.book, p.chapter, p.verse), parallel: parallel ? textOf(parallel, p.book, p.chapter, p.verse) : '', caption: `${nameOf(p.book, translation)} ${p.chapter}:${p.verse} (${names})` }));
  return { title: `${reference.trim()} (${names})`, warning: null, slides };
}

export function demoScripture(item: SessionItem, content: { reference: string; translation: string; parallel?: string }): SessionItem {
  const found = demoPassage(content.reference, content.translation, content.parallel);
  const parallel = found.slides.map(s => s.parallel);
  return { ...item, title: item.title && !item.title.includes(' (') ? item.title : found.title, kind: { kind: 'text', data: { steps: found.slides.map(s => s.text), captions: found.slides.map(s => s.caption), ...(parallel.some(Boolean) ? { parallel } : {}) } } };
}

function inScope(book: number, chapter: number, scope?: BibleSearchScope) {
  if (!scope || scope.kind === 'all') return true;
  if (scope.kind === 'old_testament') return book < 39;
  if (scope.kind === 'new_testament') return book >= 39;
  if (scope.kind === 'book') return book === scope.book;
  return book === scope.book && chapter === scope.chapter;
}

function search(query: string, translation?: string | null, scope?: BibleSearchScope): BibleSearchResults {
  const words = fold(query).replace(/["“”]/g, '').split(' ').filter(w => w && w !== 'or' && !w.startsWith('-'));
  const hits: BibleHit[] = Object.entries(KNOWN).filter(([key, text]) => {
    const [id, b, c] = key.split(' ');
    if (translation && translation !== 'all' && id !== translation) return false;
    if (!inScope(Number(b), Number(c), scope)) return false;
    return words.every(w => fold(text).split(/[^a-z']+/).some(t => t.startsWith(w)));
  }).map(([key, text]) => {
    const [id, book, chapter, verse] = key.split(' ');
    const info = BIBLES.find(b => b.id === id);
    return { book: Number(book), chapter: Number(chapter), verse: Number(verse), text, reference: `${nameOf(Number(book), id)} ${chapter}:${verse}`, translation: id, abbreviation: info?.abbreviation ?? id.toUpperCase() };
  });
  return { total: hits.length, hits };
}

function lookup(query: string, translation: string, scope?: BibleSearchScope, allTranslations?: boolean): BibleLookup {
  const hasDigit = /\d/.test(query) && !/["“”|]|\bOR\b/.test(query);
  if (hasDigit) {
    const p = demoPassage(query, translation, null);
    if (p.slides.length) return { kind: 'reference', interpreted: p.title.split(' (')[0], passage: p };
  }
  return { kind: 'search', results: search(query, allTranslations ? null : translation, scope) };
}

const outline = (translation: string): BookOutline[] => books.map((b, i) => ({ name: nameOf(i, translation), short: b.osis, verses: Array.from({ length: b.chapters }, (_, c) => versesIn(i, c + 1)) }));

function stepDemo(reference: string, translation: string, action: VerseStep): SteppedPassage {
  const found = places(reference) ?? [{ book: 42, chapter: 3, verse: 16 }];
  const last = found[found.length - 1];
  const first = found[0];
  let next = [...found];
  let focusIndex = 0;
  if (action === 'next_verse') {
    const v = last.verse < versesIn(last.book, last.chapter) ? { ...last, verse: last.verse + 1 } : { ...last, chapter: Math.min(books[last.book].chapters, last.chapter + 1), verse: 1 };
    next = [v];
  } else if (action === 'prev_verse') {
    const v = first.verse > 1 ? { ...first, verse: first.verse - 1 } : { ...first, chapter: Math.max(1, first.chapter - 1), verse: 1 };
    next = [v];
  } else if (action === 'append_next') {
    const v = last.verse < versesIn(last.book, last.chapter) ? { ...last, verse: last.verse + 1 } : { ...last, chapter: Math.min(books[last.book].chapters, last.chapter + 1), verse: 1 };
    next.push(v);
    focusIndex = next.length - 1;
  } else if (action === 'shrink_end' && next.length > 1) {
    next.pop();
    focusIndex = next.length - 1;
  }
  const f = next[0], l = next[next.length - 1];
  const ref = next.length === 1 ? `${nameOf(f.book, translation)} ${f.chapter}:${f.verse}` : `${nameOf(f.book, translation)} ${f.chapter}:${f.verse}–${l.verse}`;
  const focus = next[focusIndex];
  return { reference: ref, places: next, focusIndex, focusLabel: `${nameOf(focus.book, translation)} ${focus.chapter}:${focus.verse}` };
}

export function runBibleCommand(command: string, args: Record<string, unknown> = {}): { done: boolean; value?: unknown } {
  switch (command) {
    case 'list_bibles': return { done: true, value: BIBLES };
    case 'bible_passage': return { done: true, value: demoPassage(String(args.reference ?? ''), String(args.translation ?? 'kjv'), args.parallel as string | null) };
    case 'search_bible': return { done: true, value: search(String(args.query ?? ''), args.translation as string | null, args.scope as BibleSearchScope | undefined) };
    case 'lookup_bible': return { done: true, value: lookup(String(args.query ?? ''), String(args.translation ?? 'kjv'), args.scope as BibleSearchScope | undefined, Boolean(args.allTranslations)) };
    case 'bible_outline': return { done: true, value: outline(String(args.translation ?? 'kjv')) };
    case 'import_bible': return { done: true, value: null };
    case 'remove_bible': return { done: true };
    case 'set_bible_versification': return { done: true, value: BIBLES.find(b => b.id === args.id) ?? BIBLES[0] };
    case 'list_bible_recents': return { done: true, value: [...DEMO_RECENTS] };
    case 'record_bible_recent': {
      const ref = String(args.reference ?? ''), tr = String(args.translation ?? 'kjv'), par = (args.parallel as string | null) || undefined, look = (args.look as string | null) || undefined;
      const id = bmKey(ref, tr, par);
      const entry: BibleBookmark = { id, reference: ref, translation: tr, parallel: par, look, atMs: Date.now() };
      const idx = DEMO_RECENTS.findIndex(r => r.id === id);
      if (idx >= 0) DEMO_RECENTS.splice(idx, 1);
      DEMO_RECENTS.unshift(entry);
      return { done: true, value: entry };
    }
    case 'clear_bible_recents': DEMO_RECENTS.length = 0; return { done: true };
    case 'list_bible_favourites': return { done: true, value: [...DEMO_FAVOURITES] };
    case 'save_bible_favourite': {
      const ref = String(args.reference ?? ''), tr = String(args.translation ?? 'kjv'), par = (args.parallel as string | null) || undefined, look = (args.look as string | null) || undefined, label = (args.label as string | null) || undefined;
      const id = bmKey(ref, tr, par);
      const entry: BibleBookmark = { id, reference: ref, translation: tr, parallel: par, look, label, atMs: Date.now() };
      const idx = DEMO_FAVOURITES.findIndex(f => f.id === id);
      if (idx >= 0) DEMO_FAVOURITES[idx] = entry; else DEMO_FAVOURITES.unshift(entry);
      return { done: true, value: entry };
    }
    case 'delete_bible_favourite': {
      const idx = DEMO_FAVOURITES.findIndex(f => f.id === args.id);
      if (idx >= 0) DEMO_FAVOURITES.splice(idx, 1);
      return { done: true };
    }
    case 'list_favourite_bibles': return { done: true, value: [...DEMO_FAV_BIBLES] };
    case 'toggle_favourite_bible': {
      const id = String(args.id ?? '');
      const idx = DEMO_FAV_BIBLES.indexOf(id);
      if (idx >= 0) DEMO_FAV_BIBLES.splice(idx, 1); else DEMO_FAV_BIBLES.push(id);
      return { done: true, value: [...DEMO_FAV_BIBLES] };
    }
    case 'step_bible_reference': return { done: true, value: stepDemo(String(args.reference ?? ''), String(args.translation ?? 'kjv'), args.action as VerseStep) };
    case 'list_bible_catalogue': return { done: true, value: [] };
    case 'download_bible': return { done: true, value: BIBLES[0] };
    case 'get_online_bible_settings': return { done: true, value: { hasEsvKey: false, hasApiBibleKey: false, enabled: [] } };
    case 'save_online_bible_keys': return { done: true, value: { hasEsvKey: false, hasApiBibleKey: false, enabled: [] } };
    case 'browse_online_bibles': return { done: true, value: [] };
    case 'enable_online_bible': return { done: true, value: BIBLES[0] };
    case 'disable_online_bible': return { done: true };
    case 'clear_online_bible_cache': return { done: true, value: 0 };
    case 'update_bible_license': return { done: true, value: BIBLES[0] };
    default: return { done: false };
  }
}
