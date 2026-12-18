import { useEffect, useState } from 'react';
import { invoke, isTauri } from '../api/tauri';

export type UploadedFont = { file: string; families: string[] };
export type FontList = { families: string[]; uploaded: UploadedFont[] };

export const BUILT_IN_FONTS = ['Geist', 'Arial', 'Verdana', 'Tahoma', 'Segoe UI', 'Georgia', 'Times New Roman', 'Trebuchet MS', 'Impact', 'sans-serif', 'serif', 'monospace'];

const empty: FontList = { families: [], uploaded: [] };
const listeners = new Set<(list: FontList) => void>();
let current = empty;
let loading: Promise<void> | null = null;

const registered = new Set<string>();

async function register(font: UploadedFont) {
  if (registered.has(font.file) || typeof FontFace === 'undefined') return;
  registered.add(font.file);
  try {
    const bytes = await invoke<ArrayBuffer>('read_font', { file: font.file });
    for (const family of font.families) document.fonts.add(await new FontFace(family, bytes.slice(0)).load());
  } catch { registered.delete(font.file); }
}

export async function refreshFonts() {
  if (!isTauri()) return;
  try { current = await invoke<FontList>('list_fonts'); } catch { return; }
  listeners.forEach(listener => listener(current));
  current.uploaded.forEach(font => void register(font));
}

export function useFonts(): FontList {
  const [list, setList] = useState(current);
  useEffect(() => {
    listeners.add(setList);
    if (!loading && current === empty) loading = refreshFonts();
    return () => { listeners.delete(setList); };
  }, []);
  return list;
}

export function fontChoices(list: FontList): string[] {
  const seen = new Set<string>();
  return [...BUILT_IN_FONTS, ...list.uploaded.flatMap(f => f.families), ...list.families].filter(name => !seen.has(name.toLowerCase()) && seen.add(name.toLowerCase()));
}
