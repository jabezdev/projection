import { useEffect, useState } from 'react';
import { invoke } from './tauri';
import type { BibleInfo, BibleLookup, BibleSearchResults, BibleSearchScope, BookOutline, Passage } from './models';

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

export function useBibleSearch(query: string, translation: string, scope: BibleSearchScope = { kind: 'all' }) {
  const key = query.trim().length >= 2 ? JSON.stringify([query.trim(), translation, scope]) : '';
  const [hits, setHits] = useState<{ key: string; value: BibleSearchResults } | null>(null);
  useEffect(() => {
    if (!key) return;
    let disposed = false;
    const timer = window.setTimeout(() => {
      void invoke<BibleSearchResults>('search_bible', { query, translation, scope })
        .then(found => { if (!disposed) setHits({ key, value: found ?? { total: 0, hits: [] } }); })
        .catch(() => { if (!disposed) setHits({ key, value: { total: 0, hits: [] } }); });
    }, 200);
    return () => { disposed = true; window.clearTimeout(timer); };
  }, [key, query, translation, scope]);
  return key && hits?.key === key ? hits.value : null;
}

export function useBibleLookup(query: string, translation: string, scope: BibleSearchScope, allTranslations: boolean) {
  const trimmed = query.trim();
  const key = trimmed.length >= 2 ? JSON.stringify([trimmed, translation, scope, allTranslations]) : '';
  const [result, setResult] = useState<{ key: string; value: BibleLookup } | null>(null);
  useEffect(() => {
    if (!key) return;
    let disposed = false;
    const timer = window.setTimeout(() => {
      void invoke<BibleLookup>('lookup_bible', { query: trimmed, translation, scope, allTranslations })
        .then(found => { if (!disposed) setResult({ key, value: found }); })
        .catch(() => { if (!disposed) setResult({ key, value: { kind: 'search', results: { total: 0, hits: [] } } }); });
    }, 180);
    return () => { disposed = true; window.clearTimeout(timer); };
  }, [key, trimmed, translation, scope, allTranslations]);
  return key && result?.key === key ? result.value : null;
}
