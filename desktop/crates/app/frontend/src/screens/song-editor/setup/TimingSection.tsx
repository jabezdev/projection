import { useEffect, useMemo, useRef, useState } from 'react';
import { formatLrcTime, parseLrcTime } from '../../../song/chords';
import { expandAutoChorus, sectionCode, slides } from '../../../song/song';
import type { SongState } from '../useSongState';

type SlideRow = { entry: number; slide: number; code: string; text: string };

export default function TimingSection({ s }: { s: SongState }) {
  const rows = useMemo<SlideRow[]>(() => {
    const order = s.autoChorus ? expandAutoChorus(s.parsed.sections, s.parsed.arrangement) : s.parsed.arrangement;
    const out: SlideRow[] = [];
    order.forEach((id, entry) => {
      const section = s.parsed.sections.find(sec => sec.id === id);
      if (!section) return;
      const code = sectionCode(section);
      slides(section).forEach((text, slide) => out.push({ entry, slide, code, text: text.split('\n')[0] ?? '' }));
    });
    return out;
  }, [s.parsed.sections, s.parsed.arrangement, s.autoChorus]);

  const [tapping, setTapping] = useState(false);
  const [tapIndex, setTapIndex] = useState(0);
  const [lrcOpen, setLrcOpen] = useState(false);
  const [lrcText, setLrcText] = useState('');
  const startedAt = useRef(0);

  const timeOf = (entry: number, slide: number) => s.timings.find(t => t.entry === entry && t.slide === slide)?.atMs;

  const setTime = (entry: number, slide: number, atMs: number | null) => {
    const rest = s.timings.filter(t => !(t.entry === entry && t.slide === slide));
    s.setTimings(atMs === null ? rest : [...rest, { entry, slide, atMs }]);
  };

  const stamp = () => {
    const row = rows[tapIndex];
    if (!row) { setTapping(false); return; }
    setTime(row.entry, row.slide, Math.max(0, Date.now() - startedAt.current));
    if (tapIndex + 1 >= rows.length) setTapping(false);
    else setTapIndex(i => i + 1);
  };

  useEffect(() => {
    if (!tapping) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.code === 'Space') { e.preventDefault(); stamp(); }
      if (e.key === 'Escape') { e.preventDefault(); setTapping(false); }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });

  const importLrc = () => {
    const times = lrcText.split('\n').map(l => /^\[([^\]]+)\]/.exec(l.trim())?.[1]).filter((t): t is string => !!t).map(parseLrcTime).filter((ms): ms is number => ms !== null);
    if (!times.length) return;
    s.setTimings(rows.slice(0, times.length).map((row, i) => ({ entry: row.entry, slide: row.slide, atMs: times[i] })));
    setLrcText('');
    setLrcOpen(false);
  };

  return <section className="song-setup-card">
    <header className="song-setup-head">
      <span className="label-text">Timed lyrics</span>
      <div className="song-setup-actions">
        {tapping
          ? <>
            <button className="primary-action" onClick={stamp}>Stamp slide {tapIndex + 1} (Space)</button>
            <button onClick={() => setTapping(false)}>Stop</button>
          </>
          : <button disabled={!rows.length} onClick={() => { startedAt.current = Date.now(); setTapIndex(0); setTapping(true); }}>Tap timing</button>}
        <button onClick={() => setLrcOpen(v => !v)}>Paste LRC</button>
        {s.timings.length > 0 && <button onClick={() => s.setTimings([])}>Clear</button>}
      </div>
    </header>
    {lrcOpen && <div className="song-setup-lrc">
      <textarea rows={4} aria-label="LRC timestamps" placeholder={'[00:05.00] First slide\n[00:14.50] Second slide'} value={lrcText} onChange={e => setLrcText(e.target.value)}/>
      <button className="primary-action" onClick={importLrc}>Apply timestamps</button>
    </div>}
    {!rows.length && <p className="field-hint">Add lyrics in the Words tab to time each slide.</p>}
    {rows.length > 0 && <div className="song-timing-list">
      {rows.map((row, idx) => {
        const ms = timeOf(row.entry, row.slide);
        return <TimingRow key={`${row.entry}-${row.slide}`} active={tapping && tapIndex === idx} code={row.code} text={row.text} ms={ms} onChange={next => setTime(row.entry, row.slide, next)}/>;
      })}
    </div>}
  </section>;
}

function TimingRow({ active, code, text, ms, onChange }: { active: boolean; code: string; text: string; ms?: number; onChange: (ms: number | null) => void }) {
  const formatted = ms != null ? formatLrcTime(ms) : '';
  const [draft, setDraft] = useState<string | null>(null);
  const commit = () => {
    if (draft === null) return;
    const trimmed = draft.trim();
    if (!trimmed) onChange(null);
    else {
      const parsed = parseLrcTime(trimmed);
      if (parsed !== null) onChange(parsed);
    }
    setDraft(null);
  };
  return <div className={`song-timing-row ${active ? 'is-active' : ''}`}>
    <span className="part-code-badge">{code}</span>
    <span className="song-timing-line">{text}</span>
    <input className="song-timing-input tabular" aria-label={`Timestamp for ${code}: ${text}`} placeholder="mm:ss.cc" value={draft ?? formatted} onChange={e => setDraft(e.target.value)} onBlur={commit} onKeyDown={e => { if (e.key === 'Enter') { e.preventDefault(); commit(); } if (e.key === 'Escape') { e.stopPropagation(); setDraft(null); } }}/>
  </div>;
}
