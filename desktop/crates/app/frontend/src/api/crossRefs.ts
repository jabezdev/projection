import { useEffect, useState } from 'react';
import { invoke } from './tauri';

export type CrossReference = { reference: string; text: string; book: number; chapter: number; verse: number; votes: number };
export type CrossReferences = { available: boolean; items: CrossReference[] };

const none: CrossReferences = { available: false, items: [] };

export function useCrossReferences(translation: string, place: { book: number; chapter: number; verse: number } | null) {
  const book = place?.book, chapter = place?.chapter, verse = place?.verse;
  const key = place ? `${translation}:${book}:${chapter}:${verse}` : '';
  const [found, setFound] = useState<{ key: string; value: CrossReferences } | null>(null);
  useEffect(() => {
    if (!key) return;
    let disposed = false;
    void invoke<CrossReferences>('bible_cross_references', { translation, book, chapter, verse })
      .then(value => { if (!disposed) setFound({ key, value }); })
      .catch(() => { if (!disposed) setFound({ key, value: none }); });
    return () => { disposed = true; };
  }, [key, translation, book, chapter, verse]);
  return key && found?.key === key ? found.value : none;
}
