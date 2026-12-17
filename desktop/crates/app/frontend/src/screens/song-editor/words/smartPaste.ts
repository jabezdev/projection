import { useState, type ClipboardEvent } from 'react';
import { isTauri } from '../../../api/tauri';
import { cleanLyrics } from '../../../data/api';
import type { SongState } from '../useSongState';

type Note = { text: string; undo: () => void };

export function useSmartPaste(s: SongState) {
  const [note, setNote] = useState<Note | null>(null);

  async function onPaste(event: ClipboardEvent<HTMLTextAreaElement>) {
    const text = event.clipboardData.getData('text/plain');
    if (!isTauri() || !text.includes('\n')) return;
    event.preventDefault();
    const { selectionStart, selectionEnd, value } = event.currentTarget;
    const splice = (insert: string) => value.slice(0, selectionStart) + insert + value.slice(selectionEnd);
    try {
      const cleaned = await cleanLyrics(text);
      const before = { name: s.name, authors: s.authors, key: s.key, credits: s.credits };
      const found: string[] = [];
      s.setSheet(splice(cleaned.sheet));
      if (cleaned.title && !s.name.trim()) { s.setName(cleaned.title); found.push('title'); }
      if (cleaned.authors.length && !s.authors.trim()) { s.setAuthors(cleaned.authors.join(', ')); found.push('authors'); }
      if (cleaned.key && !s.key.trim()) { s.setKey(cleaned.key); found.push('key'); }
      const credits = { ...s.credits, copyright: s.credits.copyright || cleaned.copyright || undefined, ccli: s.credits.ccli || cleaned.ccli || undefined };
      if (credits.copyright !== s.credits.copyright || credits.ccli !== s.credits.ccli) { s.setCredits(credits); found.push('copyright line'); }
      const parts = [...cleaned.notes, ...(found.length ? [`Found the ${found.join(', ')}.`] : [])];
      const changed = parts.length > 0 || cleaned.sheet.trim() !== text.trim();
      setNote(changed ? { text: `Tidied the pasted lyrics. ${parts.join(' ')}`.trim(), undo: () => {
        s.setSheet(splice(text)); s.setName(before.name); s.setAuthors(before.authors); s.setKey(before.key); s.setCredits(before.credits); setNote(null);
      } } : null);
    } catch {
      s.setSheet(splice(text));
    }
  }

  return { note, onPaste, dismiss: () => setNote(null) };
}
