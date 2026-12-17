import { useMemo, useState } from 'react';
import { invoke } from '../../api/tauri';
import type { Song } from '../../api/models';
import { searchLibrary } from '../../library/search';
import { fieldById, fields, fillSelected, findReplace, numberSelected, setField, type Edits, type FieldId } from '../../library/tidy/fields';
import Modal from '../../ui/modal/Modal';

const PAGE = 150;

export default function BulkEditor({ songs, onSaved, onClose }: { songs: Song[]; onSaved: () => Promise<void>; onClose: () => void }) {
  const [edits, setEdits] = useState<Edits>(new Map());
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [query, setQuery] = useState('');
  const [limit, setLimit] = useState(PAGE);
  const [field, setFieldId] = useState<FieldId>('songbook');
  const [find, setFind] = useState('');
  const [value, setValue] = useState('');
  const [start, setStart] = useState('1');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const rows = useMemo(() => searchLibrary(query, songs, [], Infinity).flatMap(r => r.kind === 'song' ? [r.song] : []), [query, songs]);
  const visible = rows.slice(0, limit);
  const toggle = (id: string) => setSelected(old => { const next = new Set(old); if (!next.delete(id)) next.add(id); return next; });
  const pick = (all: boolean) => setSelected(all ? new Set(rows.map(s => s.id)) : new Set());
  async function save() {
    setBusy(true); setError('');
    try { await invoke('update_songs', { songs: [...edits.values()] }); await onSaved(); onClose(); } catch (e) { setError(String(e)); setBusy(false); }
  }
  return <Modal onDismiss={() => { if (!busy) onClose(); }}>
    <section className="library-tool bulk-editor" role="dialog" aria-modal="true" aria-label="Edit song details">
      <header className="library-tool-head">
        <h2>Edit song details</h2>
        <input aria-label="Find songs to edit" placeholder="Search titles and lyrics…" value={query} onChange={e => { setQuery(e.target.value); setLimit(PAGE); }}/>
        <span className="grow"/>
        <small>{edits.size} changed</small>
        <button disabled={busy} onClick={onClose}>Cancel</button>
        <button className="primary-action" disabled={busy || !edits.size} onClick={() => void save()}>{busy ? 'Saving…' : 'Save changes'}</button>
      </header>
      {error && <p className="ui-error" role="alert">{error}</p>}
      <div className="library-tool-bar" role="group" aria-label="Change many songs at once">
        <select aria-label="Detail to change" value={field} onChange={e => setFieldId(e.target.value as FieldId)}>{fields.map(f => <option key={f.id} value={f.id}>{f.label}</option>)}</select>
        <input aria-label="Value" placeholder="New value" value={value} onChange={e => setValue(e.target.value)}/>
        <button disabled={!selected.size} title="Set it on every ticked song" onClick={() => setEdits(fillSelected(songs, edits, selected, field, value))}>Set on {selected.size} ticked</button>
        <input aria-label="Text to find" placeholder="Find" value={find} onChange={e => setFind(e.target.value)}/>
        <button disabled={!find} title="Replace the find text with the value, in every song" onClick={() => setEdits(findReplace(songs, edits, field, find, value))}>Replace in all</button>
        <input className="narrow" aria-label="First number" inputMode="numeric" value={start} onChange={e => setStart(e.target.value)}/>
        <button disabled={!selected.size || !Number.isInteger(Number(start))} title="Give the ticked songs consecutive numbers, in list order" onClick={() => setEdits(numberSelected(rows, edits, selected, Number(start)))}>Number ticked</button>
      </div>
      <div className="library-tool-scroll">
        <table>
          <thead><tr><th><input type="checkbox" aria-label="Tick all shown songs" checked={!!rows.length && selected.size === rows.length} onChange={e => pick(e.target.checked)}/></th>{fields.map(f => <th key={f.id}>{f.label}</th>)}</tr></thead>
          <tbody>{visible.map(song => {
            const current = edits.get(song.id) ?? song;
            return <tr key={song.id} className={edits.has(song.id) ? 'is-changed' : ''}>
              <td><input type="checkbox" aria-label={`Tick ${song.title}`} checked={selected.has(song.id)} onChange={() => toggle(song.id)}/></td>
              {fields.map(f => <td key={f.id} className={f.narrow ? 'narrow' : ''}><input aria-label={`${f.label} of ${song.title}`} value={f.get(current)} onChange={e => setEdits(setField(edits, song, f.id, e.target.value))} spellCheck={false}/></td>)}
            </tr>;
          })}</tbody>
        </table>
        {!rows.length && <p className="empty-panel">No songs match.</p>}
        {rows.length > limit && <button className="library-tool-more" onClick={() => setLimit(limit + PAGE)}>Show {Math.min(PAGE, rows.length - limit)} more of {rows.length - limit} left</button>}
      </div>
      <footer className="library-tool-foot">{fieldById(field).label}: “Set” fills the ticked songs, “Replace” changes matching text in every song, “Number” counts up from the first number. Nothing is saved until you press Save changes.</footer>
    </section>
  </Modal>;
}
