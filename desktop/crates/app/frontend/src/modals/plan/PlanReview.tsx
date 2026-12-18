import { useState } from 'react';
import type { Built, Row } from '../../service/plan/build';
import type { Plan } from '../../service/plan/types';

type Props = { plan: Plan; built: Built; defaultWhen: number; onBack: () => void; onClose: () => void; onCreate: (title: string, when: number, keep: Set<string>) => Promise<void> };

const localInput = (ms: number) => { const d = new Date(ms); d.setMinutes(d.getMinutes() - d.getTimezoneOffset()); return d.toISOString().slice(0, 16); };
const LABEL: Record<Row['status'], string> = { header: 'Section', matched: 'In library', new: 'New song', missing: 'Placeholder', scripture: 'Reading', text: 'Text' };

export default function PlanReview({ plan, built, defaultWhen, onBack, onClose, onCreate }: Props) {
  const [title, setTitle] = useState(plan.title || 'Service');
  const [when, setWhen] = useState(localInput(defaultWhen));
  const [skipped, setSkipped] = useState<Set<string>>(new Set());
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const toggle = (id: string) => { const next = new Set(skipped); if (!next.delete(id)) next.add(id); setSkipped(next); };
  const missing = built.rows.filter(r => r.status === 'missing' && !skipped.has(r.itemId)).length;
  async function create() {
    const ms = new Date(when).getTime();
    if (busy || !Number.isFinite(ms)) return;
    setBusy(true); setError('');
    try { await onCreate(title.trim() || 'Service', ms, new Set(built.rows.filter(r => !skipped.has(r.itemId)).map(r => r.itemId))); }
    catch (e) { setError(String(e)); setBusy(false); }
  }
  return <section className="compact-modal import-plan-modal" role="dialog" aria-modal="true" aria-label="Review the plan" aria-busy={busy}>
    <header>Review the plan<button className="icon-button" aria-label="Close" onClick={onClose}>✕</button></header>
    {error && <p role="alert" className="ui-error">{error}</p>}
    <div className="settings-fields import-plan-fields">
      <label>Name<input value={title} onChange={e => setTitle(e.target.value)}/></label>
      <label>Date and time<input type="datetime-local" value={when} onChange={e => setWhen(e.target.value)}/></label>
    </div>
    <ul className="import-plan-rows" aria-label="Items in the plan">{built.rows.map(row => <li key={row.itemId} className={`is-${row.status}${skipped.has(row.itemId) ? ' is-skipped' : ''}`}>
      <label className="setting-check"><input type="checkbox" checked={!skipped.has(row.itemId)} onChange={() => toggle(row.itemId)}/><span>{row.status === 'header' ? row.title : row.detail}</span></label>
      <small>{LABEL[row.status]}</small>
    </li>)}</ul>
    {missing > 0 && <p className="field-hint">{missing} song{missing > 1 ? 's are' : ' is'} not in the library and came without lyrics. They are added as text placeholders so the order stays right.</p>}
    <div className="modal-actions"><button onClick={onBack} disabled={busy}>Back</button><span className="grow"/><button onClick={onClose} disabled={busy}>Cancel</button><button className="primary-action" disabled={busy} onClick={() => void create()}>{busy ? 'Creating…' : 'Create service'}</button></div>
  </section>;
}
