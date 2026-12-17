import { useState } from 'react';
import Modal from '../../ui/modal/Modal';
import { splitSlides } from '../../song/song';

type Props = { canUse: boolean; onSubmit: (title: string, steps: string[], show: boolean) => Promise<void>; onClose: () => void };

export default function QuickTextDialog({ canUse, onSubmit, onClose }: Props) {
  const [text, setText] = useState('');
  const [title, setTitle] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const steps = splitSlides(text);
  async function submit(show: boolean) {
    if (busy) return;
    if (!canUse) { setError('Load a service first.'); return; }
    if (!steps.length) { setError('Type some text first.'); return; }
    setBusy(true); setError('');
    try { await onSubmit(title.trim() || 'Quick text', steps, show); onClose(); }
    catch (e) { setError(String(e)); setBusy(false); }
  }
  return <Modal onDismiss={() => { if (!busy) onClose(); }} onKeyDown={e => { if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') { e.preventDefault(); e.stopPropagation(); void submit(true); } }}>
    <form className="compact-modal quick-text-modal" role="dialog" aria-modal="true" aria-label="Quick text" aria-busy={busy} onSubmit={e => { e.preventDefault(); void submit(true); }}>
      <header>Quick text<button type="button" className="icon-button" aria-label="Close" disabled={busy} onClick={onClose}>✕</button></header>
      {error && <p className="ui-error" role="alert">{error}</p>}
      <label className="item-field">Text <small>A blank line starts a new slide. It goes in after the item that is on air, so Next carries on from it.</small>
        <textarea autoFocus className="item-editor-text" aria-label="Quick text" rows={7} value={text} placeholder="Please be seated" onChange={e => { setText(e.target.value); setError(''); }}/></label>
      <label className="item-field">Name in the service <input aria-label="Quick text name" value={title} placeholder="Quick text" onChange={e => setTitle(e.target.value)}/></label>
      <p className="field-hint">{steps.length ? `${steps.length} ${steps.length === 1 ? 'slide' : 'slides'}` : 'Nothing to show yet'}</p>
      <div className="modal-actions">
        <button type="button" disabled={busy} onClick={onClose}>Cancel</button>
        <button type="button" disabled={busy || !steps.length} onClick={() => void submit(false)}>Add to service</button>
        <button className="primary-action" disabled={busy || !steps.length} title="Ctrl+Enter">{busy ? 'Working…' : 'Show now'}</button>
      </div>
    </form>
  </Modal>;
}
