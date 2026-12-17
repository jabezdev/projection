import { useEffect, useRef, useState } from 'react';
import { emptySong, slides } from '../../song/song';
import { parseSheet, toSheet, type Parsed } from '../../song/sheet';
import type { Credits, EmphasisCue, EndSlide, LyricTiming, NamedArrangement, Song, SongAudio, SongLook, SongMusic, TitleSlide } from '../../api/models';
import { authorsText, parseAuthors } from '../../song/credits';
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
  const [notes, setNotes] = useState(initial.notes ?? '');
  const [languages, setLanguages] = useState((initial.languages ?? []).join(', '));
  const [music, setMusic] = useState<SongMusic | undefined>(initial.music);
  const [audio, setAudio] = useState<SongAudio | undefined>(initial.current.audio);
  const [timings, setTimings] = useState<LyricTiming[]>(initial.current.timings ?? []);
  const [arrangements, setArrangements] = useState<NamedArrangement[]>(initial.current.arrangements ?? []);
  const [autoChorus, setAutoChorus] = useState(!!initial.current.autoChorus);
  const [titleSlide, setTitleSlide] = useState<TitleSlide | undefined>(initial.current.titleSlide);
  const [endSlide, setEndSlide] = useState<EndSlide | undefined>(initial.current.endSlide);
  const [credits, setCredits] = useState<Credits>(initial.credits);
  const [authors, setAuthors] = useState(authorsText(initial.credits.authors));
  const [key, setKey] = useState(initial.key ?? '');
  const [history, setHistory] = useState<History>({});
  const [dirty, setDirty] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  useEffect(() => { if (song) void editHistory(song.id).then(setHistory, () => {}); }, [song]);

  const reparse = (text: string, per: PerSlide, prevSections = last.current.sections) => {
    const next = parseSheet(text, prevSections, per);
    last.current = next;
    setParsed(next);
  };
  const touch = <T,>(set: (v: T) => void) => (v: T) => { set(v); setDirty(true); };

  function load(next: Song) {
    const text = toSheet(next.current.sections, next.current.arrangement);
    setInitial(next); setName(next.title); setSheet(text); last.current = parseSheet(text, next.current.sections); setParsed(last.current);
    setBackground(next.current.background ?? ''); setCues(next.current.cues ?? []); setLook(next.current.look ?? {});
    setNotes(next.notes ?? ''); setLanguages((next.languages ?? []).join(', '));
    setMusic(next.music); setAudio(next.current.audio); setTimings(next.current.timings ?? []); setArrangements(next.current.arrangements ?? []);
    setAutoChorus(!!next.current.autoChorus); setTitleSlide(next.current.titleSlide); setEndSlide(next.current.endSlide);
    setCredits(next.credits); setAuthors(authorsText(next.credits.authors)); setKey(next.key ?? '');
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

  function setSectionBackground(sectionId: string, bg: string) {
    const updated = last.current.sections.map(sec => sec.id === sectionId ? { ...sec, background: bg || undefined } : sec);
    const next = { ...last.current, sections: updated };
    last.current = next;
    setParsed(next);
    setDirty(true);
  }

  function build(): Song | string {
    const { sections, arrangement } = parsed;
    if (!name.trim() || !arrangement.length || sections.some(s => !slides(s).length && arrangement.includes(s.id))) return 'Name the song and add lyrics. A heading with no words needs the same heading with words somewhere else.';
    const people = parseAuthors(authors);
    const kept = cues.filter(c => !c.sectionId || sections.some(s => s.id === c.sectionId));
    const lookKept = look.id || Object.keys(look.changes ?? {}).length ? { ...(look.id ? { id: look.id } : {}), ...(Object.keys(look.changes ?? {}).length ? { changes: look.changes } : {}) } : undefined;
    const langs = languages.split(',').map(l => l.trim()).filter(Boolean);
    const cleanAudio = audio?.mediaId ? { ...audio, ...(audio.volume != null ? { volume: Math.max(0, Math.min(100, Math.round(audio.volume))) } : {}) } : undefined;
    const cleanTimings = [...timings].sort((a, b) => a.atMs - b.atMs);
    const cleanArrangements = arrangements
      .map(a => ({ ...a, name: a.name.trim(), sections: a.sections.filter(id => sections.some(s => s.id === id)) }))
      .filter(a => a.name && a.sections.length);
    const cleanTitle = titleSlide?.enabled ? { enabled: true, ...(titleSlide.subtitle?.trim() ? { subtitle: titleSlide.subtitle.trim() } : {}), ...(titleSlide.showCredits ? { showCredits: true } : {}) } : undefined;
    const cleanEnd = endSlide?.enabled ? { enabled: true, kind: endSlide.kind, ...(endSlide.kind === 'marker' && endSlide.text?.trim() ? { text: endSlide.text.trim() } : {}) } : undefined;
    return {
      ...initial,
      title: name.trim(),
      key: key.trim() || undefined,
      notes: notes.trim() || undefined,
      languages: langs.length ? langs : undefined,
      music: music && (music.capo || music.bpm || music.meter) ? music : undefined,
      credits: { ...credits, authors: people.length ? people : undefined },
      current: {
        ...initial.current,
        sections,
        arrangement,
        background: background || undefined,
        cues: kept.length ? kept : undefined,
        look: lookKept,
        audio: cleanAudio,
        timings: cleanTimings.length ? cleanTimings : undefined,
        arrangements: cleanArrangements.length ? cleanArrangements : undefined,
        autoChorus: autoChorus || undefined,
        titleSlide: cleanTitle,
        endSlide: cleanEnd,
      },
    };
  }

  return {
    song, initial, name, setName: touch(setName), sheet, perSlide, parsed, background, setBackground: touch(setBackground), cues, setCues: touch(setCues), look, setLook: touch(setLook),
    notes, setNotes: touch(setNotes), languages, setLanguages: touch(setLanguages),
    music, setMusic: touch(setMusic), audio, setAudio: touch(setAudio), timings, setTimings: touch(setTimings),
    arrangements, setArrangements: touch(setArrangements), autoChorus, setAutoChorus: touch(setAutoChorus),
    titleSlide, setTitleSlide: touch(setTitleSlide), endSlide, setEndSlide: touch(setEndSlide),
    setSectionBackground,
    credits, setCredits: touch(setCredits), authors, setAuthors: touch(setAuthors), key, setKey: touch(setKey),
    history, dirty, busy, setBusy, error, setError, step, build,
    setSheet: (text: string) => { setSheet(text); setDirty(true); reparse(text, perSlide); },
    setPerSlide: (per: PerSlide) => { setPerSlide(per); setDirty(true); reparse(sheet, per); },
    setOrder: (arrangement: string[]) => { const text = toSheet(parsed.sections, arrangement); setSheet(text); setDirty(true); reparse(text, perSlide); },
  };
}
export type SongState = ReturnType<typeof useSongState>;
