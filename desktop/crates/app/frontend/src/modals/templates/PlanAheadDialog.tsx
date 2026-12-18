import { useState } from 'react';
import type { Service, ServiceTemplate } from '../../api/models';
import { planAhead, serviceTitle, type Planned } from '../../service/recurrence';
import Modal from '../../ui/modal/Modal';

type Props = { templates: ServiceTemplate[]; services: Service[]; onCreate: (rows: Planned[]) => Promise<void>; onEditTemplates: () => void; onClose: () => void };

const WEEKS = 8;
const label = (ms: number) => new Date(ms).toLocaleString(undefined, { weekday: 'short', month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' });
const keyOf = (row: Planned) => `${row.template.id}@${row.at}`;

export default function PlanAheadDialog({ templates, services, onCreate, onEditTemplates, onClose }: Props) {
  const rows = planAhead(templates, services, new Date(), WEEKS);
  const [chosen, setChosen] = useState<Set<string>>(() => new Set(rows.filter(r => !r.exists).map(keyOf)));
  const [busy, setBusy] = useState(false);
  const toggle = (key: string) => { const next = new Set(chosen); if (!next.delete(key)) next.add(key); setChosen(next); };
  const picked = rows.filter(r => !r.exists && chosen.has(keyOf(r)));
  async function create() {
    if (busy || !picked.length) return;
    setBusy(true);
    try { await onCreate(picked); } finally { setBusy(false); }
  }
  return <Modal onDismiss={onClose}>
    <section className="compact-modal new-service-modal" role="dialog" aria-modal="true" aria-label="Plan ahead" aria-busy={busy}>
      <header>Plan ahead<button className="icon-button" aria-label="Close" onClick={onClose}>✕</button></header>
      {!rows.length ? <p className="field-hint">No template repeats in the next {WEEKS} weeks. In Templates, give a template a usual day and choose how it repeats, then come back here.</p> : <>
        <ul className="plan-ahead-rows" aria-label="Coming services">{rows.map(row => <li key={keyOf(row)} className={row.exists ? 'is-planned' : ''}>
          <label className="setting-check"><input type="checkbox" disabled={row.exists} checked={!row.exists && chosen.has(keyOf(row))} onChange={() => toggle(keyOf(row))}/><span>{serviceTitle(row.template)}</span></label>
          <small>{row.exists ? 'Already planned' : label(row.at)}</small>
          {row.exists && <small>{label(row.at)}</small>}
        </li>)}</ul>
        <small className="field-hint">Each service starts from its template with the usual parts. Optional parts stay out; add them later from the service.</small>
      </>}
      <div className="modal-actions"><button onClick={onEditTemplates}>Edit templates…</button><span className="grow"/><button onClick={onClose}>Cancel</button>
        <button className="primary-action" disabled={busy || !picked.length} onClick={() => void create()}>{picked.length ? `Create ${picked.length} service${picked.length > 1 ? 's' : ''}` : 'Create'}</button></div>
    </section>
  </Modal>;
}
