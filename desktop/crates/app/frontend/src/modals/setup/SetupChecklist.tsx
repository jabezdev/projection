import { useState } from 'react';
import type { OutputConfig } from '../../output/outputState';
import Modal from '../../ui/modal/Modal';
import { progress, setupSteps, type SetupTarget } from './setupSteps';
import { useSetupFacts } from './useSetupFacts';

type Props = { config: OutputConfig; onTarget: (target: SetupTarget) => void; onFinish: () => void; onClose: () => void };

export default function SetupChecklist({ config, onTarget, onFinish, onClose }: Props) {
  const steps = setupSteps(useSetupFacts(config));
  const [manual, setManual] = useState<ReadonlySet<string>>(new Set());
  const toggle = (id: string) => setManual(current => { const next = new Set(current); if (!next.delete(id)) next.add(id); return next; });
  const { done, total } = progress(steps, manual);
  return <Modal onDismiss={onClose}>
    <section className="compact-modal setup-checklist" role="dialog" aria-modal="true" aria-labelledby="setup-title">
      <header><h2 id="setup-title">Get ready for Sunday</h2><small role="status">{done} of {total} done</small></header>
      <ol>{steps.map(step => {
        const ticked = step.auto || manual.has(step.id);
        return <li key={step.id} className={ticked ? 'is-done' : ''}>
          <label className="setup-step-title"><input type="checkbox" checked={ticked} disabled={step.auto} onChange={() => toggle(step.id)}/><strong>{step.title}</strong>{step.optional && <small>Optional</small>}</label>
          <p>{step.hint}</p>
          {step.action && <button onClick={() => { onTarget(step.action!.target); if (step.id === 'look') setManual(current => new Set(current).add(step.id)); }}>{step.action.label}</button>}
        </li>;
      })}</ol>
      <div className="modal-actions"><button autoFocus onClick={onClose}>Finish later</button><button className="primary-action" onClick={onFinish}>Done, do not show again</button></div>
    </section>
  </Modal>;
}
