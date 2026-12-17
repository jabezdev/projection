import { useMemo, useState } from 'react';
import { createPortal } from 'react-dom';
import type { LiveService } from '../../api/models';
import Modal from '../../ui/modal/Modal';
import { sectionCode, sectionLabel } from '../../song/song';
import { orderOf, orderText, type PrintOptions } from '../../service/printOrder';
import { hasPlan } from '../../service/timing';
import { useRunPlan } from '../../columns/rundown/useRunPlan';
import PrintSheet from './PrintSheet';

const names = { code: sectionCode, label: sectionLabel };
const CHECKS: [keyof PrintOptions, string, string][] = [['times', 'Times', 'Planned start of each item'], ['notes', 'Notes', 'The team notes of each item'], ['lyrics', 'Words', 'Each part of a song once, and text slides']];

export default function PrintDialog({ live, onClose }: { live: LiveService; onClose: () => void }) {
  const [options, setOptions] = useState<PrintOptions>({ times: true, notes: true, lyrics: false });
  const [copied, setCopied] = useState(false);
  const [error, setError] = useState('');
  const { bySlot } = useRunPlan(live);
  const blocks = useMemo(() => orderOf(live, bySlot, options, names), [live, bySlot, options]);
  const when = new Date(live.service.scheduledAtMs).toLocaleDateString([], { weekday: 'long', year: 'numeric', month: 'long', day: 'numeric' });
  const sheet = <PrintSheet title={live.service.title} when={when} leader={live.service.leader} blocks={blocks}/>;

  async function copy() {
    setError('');
    try { await navigator.clipboard.writeText(orderText(live, blocks)); setCopied(true); window.setTimeout(() => setCopied(false), 2500); }
    catch { setError('The text could not be copied. Print it instead, or select it in the preview.'); }
  }
  return <Modal onDismiss={onClose}>
    <section className="compact-modal print-modal" role="dialog" aria-modal="true" aria-label="Print or copy the order of service">
      <header>Order of service<button type="button" className="icon-button" aria-label="Close" onClick={onClose}>✕</button></header>
      <div className="print-options" role="group" aria-label="What to include">
        {CHECKS.map(([key, label, hint]) => <label key={key} className="setting-check"><input type="checkbox" checked={options[key]} disabled={key === 'times' && !hasPlan(live)} onChange={e => setOptions({ ...options, [key]: e.target.checked })}/>{label} <small>{key === 'times' && !hasPlan(live) ? 'Set a planned length or start time on an item first' : hint}</small></label>)}
      </div>
      {error && <p className="ui-error" role="alert">{error}</p>}
      <div className="print-preview" aria-label="Preview">{sheet}</div>
      <div className="modal-actions">
        <button type="button" onClick={onClose}>Close</button>
        <button type="button" onClick={() => void copy()}>{copied ? 'Copied' : 'Copy as text'}</button>
        <button type="button" className="primary-action" onClick={() => window.print()}>Print</button>
      </div>
    </section>
    {createPortal(<div className="print-root" aria-hidden="true">{sheet}</div>, document.body)}
  </Modal>;
}
