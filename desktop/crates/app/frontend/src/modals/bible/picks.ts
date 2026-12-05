import { useEffect, useRef, useState } from 'react';
import type { BookOutline, VersePlace } from '../../api/models';

const key = (p: VersePlace) => `${p.book}:${p.chapter}:${p.verse}`;
const order = (a: VersePlace, b: VersePlace) => a.book - b.book || a.chapter - b.chapter || a.verse - b.verse;
const tidy = (list: VersePlace[]) => [...new Map(list.map(p => [key(p), p])).values()].sort(order);

export const samePlace = (a: VersePlace | null | undefined, b: VersePlace | null | undefined) => !!a && !!b && key(a) === key(b);

export function placeLabel(p: VersePlace, outline: BookOutline[] | null) {
  const book = outline?.[p.book];
  if (!book) return '';
  return book.verses.length === 1 ? `${book.name} ${p.verse}` : `${book.name} ${p.chapter}:${p.verse}`;
}

export function referenceOf(picks: VersePlace[], outline: BookOutline[] | null) {
  if (!outline) return '';
  const parts: string[] = [];
  let book = -1, chapter = -1;
  for (let i = 0; i < picks.length; i++) {
    const start = picks[i];
    let end = start;
    while (i + 1 < picks.length && picks[i + 1].book === start.book && picks[i + 1].chapter === start.chapter && picks[i + 1].verse === end.verse + 1) end = picks[++i];
    const run = end.verse > start.verse ? `${start.verse}-${end.verse}` : `${start.verse}`;
    const single = outline[start.book]?.verses.length === 1;
    if (start.book !== book) parts.push(`; ${outline[start.book]?.name ?? ''} ${single ? run : `${start.chapter}:${run}`}`);
    else if (start.chapter !== chapter) parts.push(`; ${start.chapter}:${run}`);
    else parts.push(`, ${run}`);
    book = start.book; chapter = start.chapter;
  }
  return parts.join('').slice(2);
}

export function usePicks() {
  const [view, setView] = useState({ book: 42, chapter: 3 });
  const [picks, setPicks] = useState<VersePlace[]>([]);
  const [painting, setPainting] = useState(false);
  const [last, setLast] = useState<VersePlace | null>(null);
  const drag = useRef<{ anchor: number; add: boolean; base: VersePlace[]; view: typeof view } | null>(null);

  useEffect(() => {
    const up = () => { if (drag.current) { drag.current = null; setPainting(false); } };
    window.addEventListener('pointerup', up);
    window.addEventListener('blur', up);
    return () => { window.removeEventListener('pointerup', up); window.removeEventListener('blur', up); };
  }, []);

  function paint(to: number) {
    const d = drag.current!;
    const low = Math.min(to, d.anchor), high = Math.max(to, d.anchor);
    const range = Array.from({ length: high - low + 1 }, (_, i) => ({ ...d.view, verse: low + i }));
    const inRange = new Set(range.map(key));
    const kept = d.base.filter(p => !inRange.has(key(p)));
    setPicks(tidy(d.add ? [...kept, ...range] : kept));
    if (d.add) setLast({ ...d.view, verse: d.anchor });
  }

  const isPicked = (verse: number) => picks.some(p => p.book === view.book && p.chapter === view.chapter && p.verse === verse);
  return {
    view, picks, painting, last,
    setView, isPicked,
    choose: (list: VersePlace[], jump = true) => { const next = tidy(list); setPicks(next); setLast(next[0] ?? null); if (jump && next[0]) setView({ book: next[0].book, chapter: next[0].chapter }); },
    add: (place: VersePlace) => { setPicks(list => tidy([...list, place])); setLast(place); },
    clear: () => { setPicks([]); setLast(null); },
    down: (verse: number) => { drag.current = { anchor: verse, add: !isPicked(verse), base: picks, view }; setPainting(true); paint(verse); },
    enter: (verse: number) => { if (drag.current) paint(verse); },
  };
}
export type Picks = ReturnType<typeof usePicks>;
