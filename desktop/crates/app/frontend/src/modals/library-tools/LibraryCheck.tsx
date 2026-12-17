import { useMemo, useState } from 'react';
import { invoke } from '../../api/tauri';
import type { Song } from '../../api/models';
import { findDuplicates, merge } from '../../library/tidy/duplicates';
import { problems, withProblem } from '../../library/tidy/quality';
import { arranged, slides } from '../../song/song';
import { bookLabel } from '../../library/songLabel';
import Modal from '../../ui/modal/Modal';

type Tab = 'duplicates' | 'details';

export default function LibraryCheck({ songs, confirm, onEdit, onChanged, onClose }: { songs: Song[]; confirm: (message: string, action: string) => Promise<boolean>; onEdit: (id: string) => void; onChanged: () => Promise<void>; onClose: () => void }) {
  const [tab, setTab] = useState<Tab>('duplicates');
  const [problem, setProblem] = useState(problems[0].id);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const groups = useMemo(() => findDuplicates(songs), [songs]);
  const flagged = useMemo(() => withProblem(songs, problem), [songs, problem]);
  async function keep(keeper: Song, others: Song[]) {
    if (busy || !(await confirm(`Keep “${keeper.title}” and delete ${others.length === 1 ? `“${others[0].title}”` : `the other ${others.length} copies`}? Services that use a deleted copy keep showing it. Tags and missing details are copied over.`, 'Keep this one'))) return;
    setBusy(true); setError('');
    try { const merged = merge(keeper, others); await invoke('update_songs', { songs: [merged.keeper, ...merged.archived] }); await onChanged(); } catch (e) { setError(String(e)); } finally { setBusy(false); }
  }
  return <Modal onDismiss={() => { if (!busy) onClose(); }}>
    <section className="library-tool library-check" role="dialog" aria-modal="true" aria-label="Check the library">
      <header className="library-tool-head">
        <h2>Check the library</h2>
        <nav className="seam-row" role="tablist" aria-label="Checks">
          <button role="tab" aria-selected={tab === 'duplicates'} onClick={() => setTab('duplicates')}>Duplicates ({groups.length})</button>
          <button role="tab" aria-selected={tab === 'details'} onClick={() => setTab('details')}>Missing details</button>
        </nav>
        <span className="grow"/>
        <button disabled={busy} onClick={onClose}>Close</button>
      </header>
      {error && <p className="ui-error" role="alert">{error}</p>}
      {tab === 'duplicates' && <div className="library-tool-scroll">
        {!groups.length && <p className="empty-panel">No duplicate songs found.</p>}
        {groups.map(group => <section key={group.songs.map(s => s.id).join()} className="duplicate-group">
          <ul>{group.songs.map(song => <li key={song.id}>
            <div><strong>{song.title}</strong><small>{[bookLabel(song), `${arranged(song.current).flatMap(p => slides(p)).length} slides`, song.credits.ccli && `CCLI ${song.credits.ccli}`].filter(Boolean).join(', ')}</small>
              <p>{slides(song.current.sections[0] ?? { id: '', kind: 'other', lyrics: '' })[0]?.split('\n').slice(0, 2).join(' / ')}</p></div>
            <button disabled={busy} onClick={() => onEdit(song.id)}>Open</button>
            <button disabled={busy} onClick={() => void keep(song, group.songs.filter(o => o.id !== song.id))}>Keep this one</button>
          </li>)}</ul>
        </section>)}
      </div>}
      {tab === 'details' && <div className="library-tool-scroll">
        <div className="seam-row library-problems" role="group" aria-label="What is missing">{problems.map(p => <button key={p.id} aria-pressed={problem === p.id} onClick={() => setProblem(p.id)}>{p.label} ({withProblem(songs, p.id).length})</button>)}</div>
        {!flagged.length && <p className="empty-panel">Every song has this.</p>}
        <ul className="library-problem-list">{flagged.map(song => <li key={song.id}><strong>{song.title}</strong><span>{bookLabel(song)}</span><button onClick={() => onEdit(song.id)}>Open</button></li>)}</ul>
      </div>}
    </section>
  </Modal>;
}
