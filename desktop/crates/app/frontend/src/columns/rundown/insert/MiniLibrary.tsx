import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { Icon } from '../../../ui/Icons';
import { isTauri } from '../../../api/tauri';
import type { CaptureKind, CaptureSource, MediaFile, Song } from '../../../api/models';
import { searchLibrary } from '../../../library/search';
import { draftSteps } from '../../../song/song';
import { backgroundPath } from '../../../api/resolve';
import { MediaThumb } from '../../../library/Thumbs';
import { SlidePreview } from '../../../song/SlidePreview';
import { useCaptureSources } from './useCaptureSources';
import { t } from '../../../i18n';

export type LibraryPick = { kind: 'song'; song: Song } | { kind: 'media'; media: MediaFile } | { kind: 'capture'; source: CaptureSource } | { kind: 'text' } | { kind: 'scripture' };
type Filter = 'all' | 'song' | 'video' | 'image' | 'audio' | 'capture';

export default function MiniLibrary({ top, left, where, songs, media, onPick, onImport, onSlides, onNewSong, onClose }: {
  top: number; left?: number; where: string; songs: Song[]; media: MediaFile[];
  onPick: (pick: LibraryPick) => Promise<void>; onImport: () => Promise<void>; onSlides: () => void; onNewSong?: () => void; onClose: () => void;
}) {
  const root = useRef<HTMLDivElement>(null);
  const search = useRef<HTMLInputElement>(null);
  useLayoutEffect(() => { search.current?.focus({ preventScroll: true }); }, []);
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState<Filter>('all');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const sources = useCaptureSources(filter === 'capture' || filter === 'all');
  useEffect(() => {
    const away = (e: PointerEvent) => { if (busy) return; const t = e.target as HTMLElement; if (!root.current?.contains(t) && !t.closest('[data-rundown-insert]')) onClose(); };
    const escape = (e: KeyboardEvent) => { if (e.key === 'Escape' && !busy) { e.stopPropagation(); onClose(); } };
    document.addEventListener('pointerdown', away);
    document.addEventListener('keydown', escape, true);
    return () => { document.removeEventListener('pointerdown', away); document.removeEventListener('keydown', escape, true); };
  }, [onClose, busy]);
  const q = query.trim().toLowerCase();
  const matches = searchLibrary(query, songs, media, Infinity);
  const songMatches = matches.flatMap(entry => entry.kind === 'song' ? [entry.song] : []);
  const mediaMatches = matches.flatMap(entry => entry.kind === 'media' ? [entry.media] : []);
  const pick = async (choice: LibraryPick) => {
    if (busy) return;
    setBusy(true); setError('');
    try { await onPick(choice); } catch (e) { setError(String(e)); } finally { setBusy(false); }
  };
  const captureMatches = sources.list.filter(s => !q || s.name.toLowerCase().includes(q));
  const show = (kind: Filter) => filter === 'all' || filter === kind;
  const counts: [Filter, string, number][] = [['all', t("All"), songs.length + media.length + sources.list.length], ['song', t("Songs"), songs.length], ['video', t("Videos"), media.filter(m => m.kind === 'video').length], ['image', t("Images"), media.filter(m => m.kind === 'image').length], ['audio', t("Audio"), media.filter(m => m.kind === 'audio').length], ['capture', t("Captures"), sources.list.length]];
  const empty = !(show('song') && songMatches.length) && !mediaMatches.some(m => m.kind !== 'presentation' && show(m.kind)) && !(show('capture') && (captureMatches.length || sources.picker));
  return <div ref={root} className={`mini-library${left !== undefined ? ' operator-library' : ''}`} role="dialog" aria-label={t("Add an item")} style={{ top, left }} data-covers-monitors="">
    <div className="mini-head"><div className="mini-heading"><strong title={where}>{where}</strong><button className="icon-button" aria-label={t("Close item picker")} disabled={busy} onClick={onClose}><Icon name="close"/></button></div><input ref={search} aria-label={t("Search the library")} placeholder={t("Search songs, lyrics, and media…")} value={query} onChange={e => setQuery(e.target.value)}/></div>
    <div className="mini-chips" role="group" aria-label={t("Type")}>{counts.map(([value, label, count]) => <button key={value} aria-pressed={filter === value} onClick={() => setFilter(value)}>{label}<span>{count}</span></button>)}</div>
    {error && <p className="ui-error" role="alert">{error}</p>}
    <div className="mini-grid">
      {show('song') && songMatches.map(song => <button key={`s${song.id}`} className="mini-tile" disabled={busy} onClick={() => void pick({ kind: 'song', song })}>
        <div className="thumb"><SlidePreview text={draftSteps(song.current)[0] || ''} background={backgroundPath(song.current.background, media)}/></div><strong>{song.title}</strong><span>{t("Song")}</span></button>)}
      {mediaMatches.filter(m => m.kind !== 'presentation' && show(m.kind)).map(m => <button key={`m${m.id}`} className="mini-tile" disabled={busy} onClick={() => void pick({ kind: 'media', media: m })}><MediaThumb kind={m.kind} path={m.path ?? ''}/><strong>{m.title}</strong><span>{{ image: t("Image"), video: t("Video"), audio: t("Audio"), presentation: t("Slides") }[m.kind]}</span></button>)}
      {show('capture') && captureMatches.map(s => <button key={`c${s.id}`} className="mini-tile" disabled={busy} onClick={() => void pick({ kind: 'capture', source: s })}><div className="thumb"><span className="thumb-tile"><Icon name="capture"/><small>{s.kind === 'window' ? t("Window") : t("Screen")}</small></span></div><strong>{s.name}</strong><span>{t("Screen capture")}</span></button>)}
      {show('capture') && sources.picker && (['screen', 'window'] as CaptureKind[]).map(kind => <button key={kind} className="mini-tile" disabled={busy} onClick={() => void sources.pick(kind).then(s => { if (s) void pick({ kind: 'capture', source: s }); }).catch(e => setError(String(e)))}><div className="thumb"><span className="thumb-tile"><Icon name="capture"/><small>{t("Choose…")}</small></span></div><strong>{t("Choose a {kind}…", { kind })}</strong><span>{t("Screen capture")}</span></button>)}
      {empty && <p className="mini-empty">{q ? t("Nothing matches. Song lyrics are searched too.") : t("Nothing here yet. Import files below, or add songs in the Library.")}</p>}
    </div>
    <div className="mini-foot">
      {onNewSong && <button disabled={busy} onClick={onNewSong}><Icon name="plus"/>{t("New song…")}</button>}
      <button disabled={busy || !isTauri()} title={isTauri() ? t("Images, videos and audio") : t("Needs the desktop app")} onClick={() => { setBusy(true); setError(''); void onImport().catch(e => setError(String(e))).finally(() => setBusy(false)); }}><Icon name="plus"/>{busy ? t("Importing…") : t("Import files…")}</button>
      <button disabled={busy} onClick={onSlides}><Icon name="plus"/>{t("Slides from PDF or images…")}</button>
      <button disabled={busy} onClick={() => void pick({ kind: 'scripture' })}><Icon name="bible"/>{t("Bible passage")}</button>
      <button disabled={busy} onClick={() => void pick({ kind: 'text' })}><Icon name="text"/>{t("Text slides")}</button>
    </div>
  </div>;
}

