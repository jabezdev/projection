import books from '../../../../../fixtures/bible-books.json';
import type { BibleHit, BibleInfo, BibleLookup, BibleSearchResults, BibleSearchScope, BookOutline, Passage, PassageSlide, SessionItem } from '../api/models';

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
    default: return { done: false };
  }
}
