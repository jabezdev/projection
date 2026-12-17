import { useEffect, useRef, useState } from 'react';
import { emptySong, slides } from '../../song/song';
import { parseSheet, toSheet, type Parsed } from '../../song/sheet';
import type { Credits, EmphasisCue, Section, Song, SongLook } from '../../api/models';
import { authorsText, parseAuthors, parseTags, tagsText } from '../../song/credits';
import { editHistory, stepEdit, type History } from '../../api/history';

export type PerSlide = number | null;

export function useSongState(song: Song | undefined, onStepped?: () => Promise<void>) {
  const [initial, setInitial] = useState(song ?? emptySong());
  const [name, setName] = useState(initial.title);
  const [sheet, setSheet] = useState(() => toSheet(initial.current.sections, initial.current.arrangement));
  const [perSlide, setPerSlide] = useState<PerSlide>(null);
  const [parsed, setParsed] = useState<Parsed>(() => parseSheet(sheet, initial.current.sections));
  const last = useRef(parsed);
  const [background, setBackground] = useState(initial.current.background ?? '');
  const [cues, setCues] = useState<EmphasisCue[]>(initial.current.cues ?? []);
  const [look, setLook] = useState<SongLook>(initial.current.look ?? {});
  const [credits, setCredits] = useState<Credits>(initial.credits);
  const [authors, setAuthors] = useState(authorsText(initial.credits.authors));
  const [key, setKey] = useState(initial.key ?? '');
  const [tags, setTags] = useState(tagsText(initial.tags));
  const [history, setHistory] = useState<History>({});
  const [dirty, setDirty] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  useEffect(() => { if (song) void editHistory(song.id).then(setHistory, () => {}); }, [song]);

  const reparse = (text: string, per: PerSlide) => { const next = parseSheet(text, last.current.sections, per); last.current = next; setParsed(next); };
  const touch = <T,>(set: (v: T) => void) => (v: T) => { set(v); setDirty(true); };

  function load(next: Song) {
    const text = toSheet(next.current.sections, next.current.arrangement);
    setInitial(next); setName(next.title); setSheet(text); last.current = parseSheet(text, next.current.sections); setParsed(last.current);
    setBackground(next.current.background ?? ''); setCues(next.current.cues ?? []); setLook(next.current.look ?? {}); setCredits(next.credits); setAuthors(authorsText(next.credits.authors)); setKey(next.key ?? ''); setTags(tagsText(next.tags));
  }

  async function step(redo: boolean) {
    if (!song || dirty || busy) return;
    setBusy(true); setError('');
    try {
      const result = await stepEdit('song', song.id, redo);
      setHistory(result.history);
      if (result.song) { load(result.song); await onStepped?.(); }
    } catch (e) { setError(String(e)); } finally { setBusy(false); }
  }

  function build(): Song | string {
    const { sections, arrangement } = parsed;
    if (!name.trim() || !arrangement.length || sections.some(s => !slides(s).length && arrangement.includes(s.id))) return 'Name the song and add lyrics. A heading with no words needs the same heading with words somewhere else.';
    const people = parseAuthors(authors);
    const kept = cues.filter(c => !c.sectionId || sections.some(s => s.id === c.sectionId));
    const lookKept = look.id || Object.keys(look.changes ?? {}).length ? { ...(look.id ? { id: look.id } : {}), ...(Object.keys(look.changes ?? {}).length ? { changes: look.changes } : {}) } : undefined;
    return { ...initial, title: name.trim(), key: key.trim() || undefined, tags: parseTags(tags), credits: { ...credits, authors: people.length ? people : undefined },
      current: { ...initial.current, sections, arrangement, background: background || undefined, cues: kept.length ? kept : undefined, look: lookKept } };
  }

  return {
    song, initial, name, setName: touch(setName), sheet, perSlide, parsed, background, setBackground: touch(setBackground), cues, setCues: touch(setCues), look, setLook: touch(setLook),
    credits, setCredits: touch(setCredits), authors, setAuthors: touch(setAuthors), key, setKey: touch(setKey), tags, setTags: touch(setTags),
    history, dirty, busy, setBusy, error, setError, step, build,
    setSheet: (text: string) => { setSheet(text); setDirty(true); reparse(text, perSlide); },
    setPerSlide: (per: PerSlide) => { setPerSlide(per); setDirty(true); reparse(sheet, per); },
    setDraft: (sections: Section[], arrangement: string[]) => { const text = toSheet(sections, arrangement); setSheet(text); setDirty(true); reparse(text, perSlide); },
    setOrder: (arrangement: string[]) => { const text = toSheet(parsed.sections, arrangement); setSheet(text); setDirty(true); reparse(text, perSlide); },
  };
}
export type SongState = ReturnType<typeof useSongState>;
