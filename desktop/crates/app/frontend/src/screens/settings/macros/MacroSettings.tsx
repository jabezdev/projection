import { useState } from 'react';
import type { Action, ActionInfo } from '../../../api/input';
import { Icon } from '../../../ui/Icons';
import type { Macro, MacroStep } from './useMacros';

type Props = { macros: Macro[]; catalog: ActionInfo[]; onSave: (macros: Macro[]) => Promise<boolean> };

const usable = (info: ActionInfo) => info.id !== 'run_macro' && info.id !== 'stop_macros';

function starter(info: ActionInfo): Action {
  const fields: Record<string, string | number> = {};
  for (const param of info.params) fields[param.name] = param.number ? 0 : '';
  return { action: info.id, ...fields } as Action;
}

function StepRow({ step, catalog, onChange, onRemove }: { step: MacroStep; catalog: ActionInfo[]; onChange: (step: MacroStep) => void; onRemove: () => void }) {
  if (step.step === 'wait') {
    return <li className="macro-step"><span>Wait</span><input aria-label="Seconds to wait" inputMode="decimal" defaultValue={step.ms / 1000} onBlur={e => onChange({ step: 'wait', ms: Math.max(0, Math.round(Number(e.target.value) * 1000) || 0) })}/><span>seconds</span><button aria-label="Remove step" onClick={onRemove}><Icon name="close"/></button></li>;
  }
  const info = catalog.find(i => i.id === step.action.action);
  const fields = step.action as Record<string, unknown>;
  const update = (patch: Record<string, unknown>) => onChange({ step: 'do', action: { ...step.action, ...patch } as Action });
  return <li className="macro-step">
    <select aria-label="Action" value={step.action.action} onChange={e => { const next = catalog.find(i => i.id === e.target.value); if (next) onChange({ step: 'do', action: starter(next) }); }}>{catalog.filter(usable).map(i => <option key={i.id} value={i.id}>{i.label}</option>)}</select>
    {info?.stateful && <select aria-label="Turn on, off or switch" value={fields.on === undefined ? 'toggle' : fields.on ? 'on' : 'off'} onChange={e => update({ on: e.target.value === 'toggle' ? undefined : e.target.value === 'on' })}><option value="on">Turn on</option><option value="off">Turn off</option><option value="toggle">Switch</option></select>}
    {info?.params.map(param => <input key={param.name} aria-label={param.name.replace('_', ' ')} placeholder={param.name.replace('_', ' ')} inputMode={param.number ? 'numeric' : 'text'} defaultValue={String(fields[param.name] ?? '')} onBlur={e => update({ [param.name]: param.number ? Number(e.target.value) || 0 : e.target.value })}/>)}
    <button aria-label="Remove step" onClick={onRemove}><Icon name="close"/></button>
  </li>;
}

export default function MacroSettings({ macros, catalog, onSave }: Props) {
  const [open, setOpen] = useState<string | null>(null);
  const change = (id: string, patch: Partial<Macro>) => void onSave(macros.map(m => m.id === id ? { ...m, ...patch } : m));
  const add = async () => {
    const name = `Macro ${macros.length + 1}`;
    if (await onSave([...macros, { id: '', name, on_start: false, steps: [] }])) setOpen(name);
  };
  return <fieldset className="macro-settings"><legend>Macros</legend>
    <small>A macro is a list of actions with waits between them. Bind one to a key or button in the list above, or turn on "When PALTO starts" to run it at startup.</small>
    {macros.map(macro => <details key={macro.id} open={open === macro.name || undefined}>
      <summary>{macro.name}{macro.on_start ? ' (at startup)' : ''}<small>{macro.steps.length} step{macro.steps.length === 1 ? '' : 's'}</small></summary>
      <label>Name<input defaultValue={macro.name} onBlur={e => { if (e.target.value.trim() && e.target.value !== macro.name) change(macro.id, { name: e.target.value }); }}/></label>
      <label className="setting-check"><input type="checkbox" checked={macro.on_start} onChange={e => change(macro.id, { on_start: e.target.checked })}/>When PALTO starts</label>
      <ol className="macro-steps">{macro.steps.map((step, index) => <StepRow key={`${index}-${JSON.stringify(step)}`} step={step} catalog={catalog} onChange={next => change(macro.id, { steps: macro.steps.map((s, i) => i === index ? next : s) })} onRemove={() => change(macro.id, { steps: macro.steps.filter((_, i) => i !== index) })}/>)}</ol>
      <span className="macro-buttons">
        <button disabled={!catalog.length} onClick={() => { const first = catalog.find(usable); if (first) change(macro.id, { steps: [...macro.steps, { step: 'do', action: starter(first) }] }); }}>Add an action</button>
        <button onClick={() => change(macro.id, { steps: [...macro.steps, { step: 'wait', ms: 1000 }] })}>Add a wait</button>
        <button onClick={() => void onSave(macros.filter(m => m.id !== macro.id))}>Delete macro</button>
      </span>
    </details>)}
    <button onClick={() => void add()}>New macro</button>
  </fieldset>;
}
