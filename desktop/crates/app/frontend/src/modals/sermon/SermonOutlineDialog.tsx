import { useState } from 'react';
import { readPreference } from '../../api/bible';
import type { ServiceItem } from '../../api/models';
import { checkReferences } from '../../service/plan/references';
import { outlineCandidates, outlineItems, parseOutline } from '../../service/sermon';
import Modal from '../../ui/modal/Modal';

type Props = { where: string; onAdd: (items: ServiceItem[]) => Promise<void>; onClose: () => void };

export default function SermonOutlineDialog({ where, onAdd, onClose }: Props) {
  const [text, setText] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  async function add() {
    if (busy || !text.trim()) return;
    setBusy(true); setError('');
    try {
      const known = await checkReferences(outlineCandidates(text));
      const preference = readPreference();
      const items = outlineItems(parseOutline(text, line => known.get(line)), preference.translation, preference.background);
      if (!items.length) throw new Error('Nothing to add yet.');
      await onAdd(items);
    } catch (e) { setError(String(e).replace(/^Error: /, '')); setBusy(false); }
  }
  return <Modal onDismiss={onClose}>
    <section className="compact-modal sermon-outline-modal" role="dialog" aria-modal="true" aria-label="Sermon outline" aria-busy={busy}>
      <header>Sermon outline<button className="icon-button" aria-label="Close" onClick={onClose}>✕</button></header>
      {error && <p role="alert" className="ui-error">{error}</p>}
      <div className="settings-fields sermon-outline-fields">
        <label className="wide">Notes<textarea autoFocus rows={14} value={text} placeholder={'# Hope in the dark\n\nHope is not a feeling.\nIt is a person.\n\nJohn 3:16\n\n# Three reasons\n\n1. God loves\n2. God gives'} onChange={e => setText(e.target.value)}/></label>
        <small className="wide">A line starting with # begins a point. A paragraph becomes a slide. A line that is only a Bible reference becomes a Bible passage, in your usual translation. {where}.</small>
      </div>
      <div className="modal-actions"><span className="grow"/><button disabled={busy} onClick={onClose}>Cancel</button><button className="primary-action" disabled={busy || !text.trim()} onClick={() => void add()}>{busy ? 'Adding…' : 'Add to service'}</button></div>
    </section>
  </Modal>;
}
