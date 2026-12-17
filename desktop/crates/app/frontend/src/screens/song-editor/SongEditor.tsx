import { useEffect, useState } from 'react';
import type { MediaFile, Song } from '../../api/models';
import { historyKey } from '../../api/history';
import HistoryButtons from '../../ui/HistoryButtons';
import Modal from '../../ui/modal/Modal';
import { useSongState } from './useSongState';
import CreditsPopover from './CreditsPopover';
import WordsPage from './words/WordsPage';
import GraphicsPage from './graphics/GraphicsPage';
import LookPage from './look/LookPage';
import SetupPage from './setup/SetupPage';

type Props = { song?: Song; backgrounds?: MediaFile[]; heading?: string; onClose: () => void; onSave: (song: Song) => Promise<void>; onStepped?: () => Promise<void> };
type Page = 'Words' | 'Look' | 'Graphics' | 'Setup';
const pages: Page[] = ['Words', 'Look', 'Graphics', 'Setup'];

export default function SongEditor({ song, backgrounds = [], heading = 'Library song', onClose, onSave, onStepped }: Props) {
  const s = useSongState(song, onStepped);
  const [page, setPage] = useState<Page>('Words');
  useEffect(() => {
    const previous = globalThis.document.activeElement as HTMLElement | null;
    return () => previous?.focus();
  }, []);
  async function save() {
    const built = s.build();
    if (typeof built === 'string') { s.setError(built); return; }
    s.setBusy(true); s.setError('');
    try { await onSave(built); } catch (e) { s.setError(String(e)); s.setBusy(false); }
  }
  return <Modal className="modal-backdrop song-editor-backdrop" onDismiss={() => { if (!s.busy) onClose(); }}>
    <div className="song-editor" role="dialog" aria-modal="true" aria-label={heading} onKeyDown={e => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') { e.preventDefault(); void save(); }
      const key = song && historyKey(e);
      if (key) { e.preventDefault(); void s.step(key === 'redo'); }
    }}>
      <header className="song-editor-bar">
        <input className="song-editor-title" aria-label="Song title" placeholder="Untitled song" autoFocus={!song} value={s.name} onChange={e => s.setName(e.target.value)}/>
        <nav className="song-editor-pages" role="tablist" aria-label="Song editor pages">{pages.map(p => <button key={p} role="tab" aria-selected={page === p} onClick={() => setPage(p)}>{p}</button>)}</nav>
        <span className="grow"/>
        <CreditsPopover s={s}/>
        {song && <HistoryButtons history={s.history} busy={s.busy} blocked={s.dirty ? 'Save or cancel your changes to step through saved edits' : undefined} onStep={redo => void s.step(redo)}/>}
        <button disabled={s.busy} onClick={onClose}>Cancel</button>
        <button className="primary-action" disabled={s.busy} onClick={() => void save()}>{s.busy ? 'Saving…' : 'Save song'}</button>
      </header>
      {s.error && <p className="ui-error" role="alert">{s.error}</p>}
      {page === 'Words' && <WordsPage s={s} backgrounds={backgrounds}/>}
      {page === 'Look' && <LookPage s={s} backgrounds={backgrounds}/>}
      {page === 'Graphics' && <GraphicsPage s={s} backgrounds={backgrounds}/>}
      {page === 'Setup' && <SetupPage s={s} media={backgrounds}/>}
    </div>
  </Modal>;
}
