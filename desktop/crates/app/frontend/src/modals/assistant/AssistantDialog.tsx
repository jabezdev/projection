import { useEffect, useRef, useState } from 'react';
import { invoke } from '../../api/tauri';
import type { Plan } from '../../api/speech';
import Modal from '../../ui/modal/Modal';
import { Icon } from '../../ui/Icons';

type Props = { activeItemId: string | null; onBible: (reference: string) => void; onSettings: () => void; onClose: () => void };
type Done = Record<number, string>;

const EXAMPLES = ['/verse John 3:16', '/timer 5', '/black', '/message Wrap up in two minutes'];

export default function AssistantDialog({ activeItemId, onBible, onSettings, onClose }: Props) {
  const [request, setRequest] = useState('');
  const [plan, setPlan] = useState<Plan | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [done, setDone] = useState<Done>({});
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => input.current?.focus(), []);
  const stale = !!plan && plan.activeItemId !== activeItemId;

  const ask = async () => {
    if (!request.trim()) return;
    setBusy(true); setError(''); setPlan(null); setDone({});
    try { setPlan(await invoke<Plan>('assistant_ask', { request })); } catch (e) { setError(String(e)); } finally { setBusy(false); }
  };
  const apply = async (index: number) => {
    const entry = plan?.steps[index];
    if (!entry) return;
    try {
      if (entry.step.action === 'show_verse') { onBible(String(entry.step.reference)); onClose(); return; }
      await invoke('assistant_do', { step: entry.step });
      setDone(d => ({ ...d, [index]: 'Done' }));
    } catch (e) { setDone(d => ({ ...d, [index]: String(e) })); }
  };
  const applyAll = async () => {
    for (let i = 0; i < (plan?.steps.length ?? 0); i++) {
      if (plan?.steps[i].step.action === 'show_verse') continue;
      await apply(i);
    }
  };

  return <Modal onDismiss={onClose}>
    <section className="assistant" role="dialog" aria-modal="true" aria-label="Assistant">
      <header className="surface-header"><div><h2>Assistant</h2></div><button className="icon-button" aria-label="Close assistant" onClick={onClose}><Icon name="close"/></button></header>
      <form className="assistant-ask" onSubmit={event => { event.preventDefault(); void ask(); }}>
        <input ref={input} aria-label="What should PALTO do?" placeholder="Ask, or type a command like /verse John 3:16" value={request} onChange={e => setRequest(e.target.value)}/>
        <button className="primary-action" disabled={busy || !request.trim()}>{busy ? 'Thinking…' : 'Ask'}</button>
      </form>
      <p className="assistant-hint">Commands starting with / work without any AI. Anything else goes to the AI model set in <button onClick={onSettings}>Settings, Speech and AI</button>. Nothing runs until you press Do it. {EXAMPLES.map(example => <button key={example} onClick={() => setRequest(example)}>{example}</button>)}</p>
      {error && <p role="alert" className="ui-error">{error}</p>}
      {plan && <div className="assistant-plan" aria-label="Proposed steps">
        {plan.say && <p>{plan.say}</p>}
        {!plan.steps.length && <p className="assistant-empty">Nothing to do for that.</p>}
        {stale && <p role="alert" className="ui-error">The service moved on since this was planned. Ask again before doing it.</p>}
        <ol>{plan.steps.map((entry, index) => <li key={index}>
          <span>{entry.label}{done[index] && <small>{done[index]}</small>}</span>
          <button disabled={stale || done[index] === 'Done'} onClick={() => void apply(index)}>{entry.step.action === 'show_verse' ? 'Open' : 'Do it'}</button>
        </li>)}</ol>
        {plan.steps.filter(s => s.step.action !== 'show_verse').length > 1 && <button className="primary-action" disabled={stale} onClick={() => void applyAll()}>Do all</button>}
      </div>}
    </section>
  </Modal>;
}
