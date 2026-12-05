import { useEffect, useState } from 'react';
import { invoke } from './tauri';
import type { BibleHit, BibleInfo, BookOutline, Passage } from './models';

const PREFERENCE_KEY = 'palto.bible';
export type BiblePreference = { translation: string; parallel: string; look?: string; background?: string };

function stored(): Record<string, unknown> {
  try { return JSON.parse(localStorage.getItem(PREFERENCE_KEY) ?? '{}') ?? {}; } catch { return {}; }
}

export function readPreference(): BiblePreference {
  const saved = stored() as Partial<BiblePreference>;
  return { translation: saved.translation || 'kjv', parallel: saved.parallel ?? '', look: saved.look || undefined, background: saved.background || undefined };
}

export function writePreference(preference: Partial<BiblePreference>) {
  try { localStorage.setItem(PREFERENCE_KEY, JSON.stringify({ ...stored(), ...preference })); } catch { return; }
}

const LAYOUT_KEY = 'palto.bible.layout';
export type BibleLayout = { slidesWidth: number; previewSize: number; follow: boolean };

export function readLayout(): BibleLayout {
  try {
    const saved = JSON.parse(localStorage.getItem(LAYOUT_KEY) ?? '{}') as Partial<BibleLayout>;
    return { slidesWidth: saved.slidesWidth ?? 440, previewSize: saved.previewSize ?? 260, follow: saved.follow ?? true };
  } catch {
    return { slidesWidth: 440, previewSize: 260, follow: true };
  }
}

export function writeLayout(layout: BibleLayout) {
  try { localStorage.setItem(LAYOUT_KEY, JSON.stringify(layout)); } catch { return; }
}

export function useOutline(translation: string) {
  const [outline, setOutline] = useState<{ translation: string; books: BookOutline[] } | null>(null);
  useEffect(() => {
    let disposed = false;
    void invoke<BookOutline[]>('bible_outline', { translation }).then(books => { if (!disposed) setOutline({ translation, books: books ?? [] }); }).catch(() => {});
    return () => { disposed = true; };
  }, [translation]);
  return outline?.books ?? null;
}

export function useBibles(revision = 0) {
  const [bibles, setBibles] = useState<BibleInfo[]>([]);
  useEffect(() => {
    let disposed = false;
    void invoke<BibleInfo[]>('list_bibles').then(list => { if (!disposed) setBibles(list ?? []); }).catch(() => {});
    return () => { disposed = true; };
  }, [revision]);
  return bibles;
}

export function usePassage(reference: string, translation: string, parallel: string) {
  const key = reference.trim() ? JSON.stringify([reference, translation, parallel]) : '';
  const [passage, setPassage] = useState<{ key: string; value: Passage } | null>(null);
  useEffect(() => {
    if (!key) return;
    let disposed = false;
    const timer = window.setTimeout(() => {
      void invoke<Passage>('bible_passage', { reference, translation, parallel: parallel || null })
        .then(found => { if (!disposed) setPassage({ key, value: found }); })
        .catch(e => { if (!disposed) setPassage({ key, value: { title: reference, warning: String(e), slides: [] } }); });
    }, 180);
    return () => { disposed = true; window.clearTimeout(timer); };
  }, [key, reference, translation, parallel]);
  return key && passage?.key === key ? passage.value : null;
}

export function useBibleSearch(query: string, translation: string) {
  const key = query.trim().length >= 3 ? JSON.stringify([query.trim(), translation]) : '';
  const [hits, setHits] = useState<{ key: string; value: BibleHit[] } | null>(null);
  useEffect(() => {
    if (!key) return;
    let disposed = false;
    const timer = window.setTimeout(() => {
      void invoke<BibleHit[]>('search_bible', { query, translation }).then(found => { if (!disposed) setHits({ key, value: found ?? [] }); }).catch(() => { if (!disposed) setHits({ key, value: [] }); });
    }, 250);
    return () => { disposed = true; window.clearTimeout(timer); };
  }, [key, query, translation]);
  return key && hits?.key === key ? hits.value : null;
}
