import { useState } from 'react';
import { invoke, isTauri } from '../../api/tauri';
import type { Built } from '../../service/plan/build';
import { referenceCandidates } from '../../service/plan/build';
import { looksLikeJson, parsePlanJson } from '../../service/plan/planJson';
import { parseRunSheet } from '../../service/plan/runSheet';
import type { Plan } from '../../service/plan/types';
import { nextOccurrence } from '../../service/templates';
import Modal from '../../ui/modal/Modal';
import PlanningCenterSource from './PlanningCenterSource';
import PlanReview from './PlanReview';

type Props = {
  build: (plan: Plan, references: string[]) => Promise<Built>;
  create: (title: string, scheduledAtMs: number, built: Built, keep: Set<string>) => Promise<void>;
  onClose: () => void;
};

type Source = 'planning-center' | 'paste' | 'address';
const SOURCES: [Source, string][] = [['planning-center', 'Planning Center'], ['paste', 'Paste a run sheet'], ['address', 'Web address']];

export default function ImportPlanDialog({ build, create, onClose }: Props) {
  const [source, setSource] = useState<Source>(isTauri() ? 'planning-center' : 'paste');
  const [text, setText] = useState('');
  const [address, setAddress] = useState('');
  const [token, setToken] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [reviewing, setReviewing] = useState<{ plan: Plan; built: Built } | null>(null);

  async function review(plan: Plan) {
    if (!plan.items.length) throw new Error('No items were found. Put one item on each line, or paste the plan as JSON.');
    setReviewing({ plan, built: await build(plan, referenceCandidates(plan)) });
  }
  async function run(work: () => Promise<void>) {
    if (busy) return;
    setBusy(true); setError('');
    try { await work(); } catch (e) { setError(String(e).replace(/^Error: /, '')); } finally { setBusy(false); }
  }
  const fromText = (body: string) => { const plan = looksLikeJson(body) ? parsePlanJson(body) : parseRunSheet(body); if (!plan) throw new Error('That is not a plan this app can read. Check the JSON, or paste one item per line.'); return review(plan); };

  if (reviewing) return <Modal onDismiss={onClose}><PlanReview plan={reviewing.plan} built={reviewing.built} defaultWhen={reviewing.plan.scheduledAtMs ?? nextOccurrence({ weekday: 0, startMinutes: 600 })}
    onBack={() => setReviewing(null)} onClose={onClose} onCreate={(title, when, keep) => create(title, when, reviewing.built, keep)}/></Modal>;

  return <Modal onDismiss={onClose}>
    <section className="compact-modal import-plan-modal" role="dialog" aria-modal="true" aria-label="Import a plan" aria-busy={busy}>
      <header>Import a plan<button className="icon-button" aria-label="Close" onClick={onClose}>✕</button></header>
      <nav className="settings-tabs" role="tablist" aria-label="Where the plan comes from">{SOURCES.filter(([id]) => isTauri() || id === 'paste').map(([id, label]) => <button key={id} role="tab" aria-selected={source === id} onClick={() => { setSource(id); setError(''); }}>{label}</button>)}</nav>
      {error && <p role="alert" className="ui-error">{error}</p>}
      {source === 'planning-center' && <PlanningCenterSource busy={busy} run={run} onPlan={review}/>}
      {source === 'paste' && <div className="settings-fields import-plan-fields">
        <label className="wide">Order of service<textarea autoFocus rows={11} value={text} placeholder={'Title: Sunday Service\nDate: 2026-12-20\nTime: 10:00 AM\n\nWELCOME\nAmazing Grace - G\nScripture: John 3:16\nOffering'} onChange={e => setText(e.target.value)}/></label>
        <small className="wide">One item per line. Numbers, bullets and times at the start are ignored; a line in capitals or ending in a colon becomes a section; songs are found in your library by name. A plan saved as JSON also works.</small>
      </div>}
      {source === 'address' && <div className="settings-fields import-plan-fields">
        <label className="wide">Web address<input autoFocus value={address} placeholder="https://example.org/plan.json" onChange={e => setAddress(e.target.value)}/></label>
        <label className="wide">Access token (if the page needs one)<input type="password" value={token} onChange={e => setToken(e.target.value)}/></label>
        <small className="wide">PALTO reads the page once, when you press Next. Nothing is checked in the background.</small>
      </div>}
      <div className="modal-actions"><span className="grow"/><button onClick={onClose}>Cancel</button>
        {source !== 'planning-center' && <button className="primary-action" disabled={busy || (source === 'paste' ? !text.trim() : !address.trim())}
          onClick={() => void run(async () => fromText(source === 'paste' ? text : await invoke<string>('fetch_plan_url', { address, token: token || null })))}>{busy ? 'Reading…' : 'Next'}</button>}
      </div>
    </section>
  </Modal>;
}
