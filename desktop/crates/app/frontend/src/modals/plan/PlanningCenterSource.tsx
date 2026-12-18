import { useCallback, useEffect, useState } from 'react';
import { invoke } from '../../api/tauri';
import type { Plan, PlanSummary } from '../../service/plan/types';

type Props = { busy: boolean; run: (work: () => Promise<void>) => Promise<void>; onPlan: (plan: Plan) => Promise<void> };

const when = (ms?: number) => ms ? new Date(ms).toLocaleString(undefined, { weekday: 'short', month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' }) : 'No date';

export default function PlanningCenterSource({ busy, run, onPlan }: Props) {
  const [connected, setConnected] = useState<boolean | null>(null);
  const [plans, setPlans] = useState<PlanSummary[]>([]);
  const [appId, setAppId] = useState('');
  const [secret, setSecret] = useState('');
  const list = useCallback(() => run(async () => setPlans(await invoke<PlanSummary[]>('pco_plans'))), [run]);
  useEffect(() => { void invoke<{ planningCenter: boolean }>('planning_status').then(s => setConnected(s.planningCenter)); }, []);
  useEffect(() => { if (connected) void list(); }, [connected, list]);

  if (connected === null) return <p className="field-hint">Loading…</p>;
  if (!connected) return <div className="settings-fields import-plan-fields">
    <label>Application ID<input autoFocus value={appId} onChange={e => setAppId(e.target.value)}/></label>
    <label>Secret<input type="password" value={secret} onChange={e => setSecret(e.target.value)}/></label>
    <small className="wide">Create a personal access token at api.planningcenteronline.com/personal_access_tokens and paste its two parts here. PALTO only reads plans; it never changes anything in Planning Center. The token stays on this computer.</small>
    <button className="primary-action" disabled={busy || !appId.trim() || !secret.trim()} onClick={() => void run(async () => { await invoke('connect_planning_center', { appId, secret }); setSecret(''); setConnected(true); })}>{busy ? 'Checking…' : 'Connect'}</button>
  </div>;
  return <div className="import-plan-plans">
    {!plans.length && <p className="field-hint">{busy ? 'Reading your plans…' : 'No upcoming plans were found.'}</p>}
    <ul>{plans.map(plan => <li key={`${plan.serviceTypeId}-${plan.planId}`}><button disabled={busy} onClick={() => void run(async () => onPlan(await invoke<Plan>('pco_plan', { serviceTypeId: plan.serviceTypeId, planId: plan.planId })))}>
      <strong>{plan.title}</strong><small>{plan.serviceType}</small><small>{when(plan.scheduledAtMs)}</small></button></li>)}</ul>
    <button className="link-action" disabled={busy} onClick={() => void run(async () => { await invoke('disconnect_planning_center'); setConnected(false); setPlans([]); })}>Disconnect Planning Center</button>
  </div>;
}
