import { useState } from 'react';
import { isPast, type Service } from '../api/models';
import { FocusTrap } from './ItemEditorModal';
import './item-editor.css';

type Patch = Pick<Service, 'title' | 'scheduledAtMs' | 'leader' | 'notes'>;
type Props = { service: Service; onSave: (patch: Patch) => Promise<void>; onClose: () => void };

const localInput = (ms: number) => { const d = new Date(ms); d.setMinutes(d.getMinutes() - d.getTimezoneOffset()); return d.toISOString().slice(0, 16); };

export default function ServiceDetailsDialog({ service, onSave, onClose }: Props) {
  const [title, setTitle] = useState(service.title);
  const initialWhen = localInput(service.scheduledAtMs);
  const [when, setWhen] = useState(initialWhen);
  const [leader, setLeader] = useState(service.leader ?? '');
  const [notes, setNotes] = useState(service.notes ?? '');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [discarding, setDiscarding] = useState(false);
  const dirty = title !== service.title || when !== initialWhen || leader !== (service.leader ?? '') || notes !== (service.notes ?? '');
  function close() { if (busy) return; if (dirty) setDiscarding(true); else onClose(); }
  async function save() {
    if (busy) return;
    if (!dirty) { onClose(); return; }
    const scheduledAtMs = when === initialWhen ? service.scheduledAtMs : new Date(when).getTime();
    if (!title.trim()) { setError('Give the service a name.'); return; }
    if (!when || !Number.isFinite(scheduledAtMs)) { setError('Choose a date and time.'); return; }
    setBusy(true); setError('');
    try { await onSave({ title: title.trim(), scheduledAtMs, leader: leader.trim() || undefined, notes: notes.trim() ? notes : undefined }); }
    catch (e) { setError(String(e)); setBusy(false); }
  }
  return <FocusTrap className="modal-backdrop" onMouseDown={e => { if (e.target === e.currentTarget) close(); }} onKeyDown={e => {
    if (e.key === 'Escape') { e.stopPropagation(); if (!busy && !e.defaultPrevented) { e.preventDefault(); if (discarding) setDiscarding(false); else close(); } }
    if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === 's') { e.preventDefault(); e.stopPropagation(); if (!discarding) void save(); }
  }}>
    <form className="compact-modal new-service-modal" role="dialog" aria-modal="true" aria-label="Service details" aria-busy={busy} onSubmit={e => { e.preventDefault(); void save(); }}>
      <header>Service details<button type="button" className="icon-button" aria-label="Close" disabled={busy} onClick={close}>✕</button></header>
      {isPast(service) && <p className="field-hint">Past service. Its song content stays pinned to the versions it used.</p>}
      {error && <p className="ui-error" role="alert">{error}</p>}
      <fieldset className="settings-fields new-service-fields service-details-fields" disabled={busy || discarding}>
        <label className="wide">Name<input autoFocus value={title} onChange={e => { setTitle(e.target.value); setError(''); }}/></label>
        <label>Date and time<input type="datetime-local" required value={when} onChange={e => { setWhen(e.target.value); setError(''); }}/></label>
        <label>Leader<input value={leader} placeholder="Who leads the service" onChange={e => setLeader(e.target.value)}/></label>
        <label className="wide">Notes<textarea rows={5} value={notes} placeholder="Anything the team should know" onChange={e => setNotes(e.target.value)}/></label>
      </fieldset>
      <div className="modal-actions"><button type="button" disabled={busy} onClick={close}>Cancel</button><button className="primary-action" disabled={busy}>{busy ? 'Saving…' : 'Save'}</button></div>
    </form>
    {discarding && <div className="modal-backdrop" onMouseDown={e => { if (e.target === e.currentTarget) setDiscarding(false); }}><section className="compact-modal confirm-modal" role="alertdialog" aria-modal="true" aria-label="Discard service details"><p>Discard your changes to the service details?</p><div className="modal-actions"><button autoFocus onClick={() => setDiscarding(false)}>Keep editing</button><button className="primary-action" onClick={onClose}>Discard</button></div></section></div>}
  </FocusTrap>;
}
