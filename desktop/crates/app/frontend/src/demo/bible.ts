import books from '../../../../../fixtures/bible-books.json';
import type { BibleHit, BibleInfo, BookOutline, Passage, PassageSlide, SessionItem } from '../api/models';

const BIBLES: BibleInfo[] = [
  { id: 'kjv', name: 'King James Version', abbreviation: 'KJV', language: 'en', bundled: true },
  { id: 'adb1905', name: 'Ang Dating Biblia (1905)', abbreviation: 'ADB1905', language: 'tl', bundled: true },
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

function search(query: string, translation: string): BibleHit[] {
  const words = fold(query).split(' ').filter(Boolean);
  return Object.entries(KNOWN).filter(([key, text]) => key.startsWith(`${translation} `) && words.every(w => fold(text).split(/[^a-z']+/).some(t => t.startsWith(w)))).map(([key, text]) => {
    const [, book, chapter, verse] = key.split(' ').map(Number);
    return { book, chapter, verse, text, reference: `${nameOf(book, translation)} ${chapter}:${verse}` };
  });
}

const outline = (translation: string): BookOutline[] => books.map((b, i) => ({ name: nameOf(i, translation), short: b.osis, verses: Array.from({ length: b.chapters }, (_, c) => versesIn(i, c + 1)) }));

export function runBibleCommand(command: string, args: Record<string, unknown> = {}): { done: boolean; value?: unknown } {
  switch (command) {
    case 'list_bibles': return { done: true, value: BIBLES };
    case 'bible_passage': return { done: true, value: demoPassage(String(args.reference ?? ''), String(args.translation ?? 'kjv'), args.parallel as string | null) };
    case 'search_bible': return { done: true, value: search(String(args.query ?? ''), String(args.translation ?? 'kjv')) };
    case 'bible_outline': return { done: true, value: outline(String(args.translation ?? 'kjv')) };
    case 'import_bible': return { done: true, value: null };
    case 'remove_bible': return { done: true };
    case 'bible_cross_references': return { done: true, value: { available: false, items: [] } };
    case 'has_cross_references': return { done: true, value: false };
    case 'import_cross_references': return { done: true, value: false };
    case 'remove_cross_references': return { done: true };
    default: return { done: false };
  }
}
