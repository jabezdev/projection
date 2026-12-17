import { useEffect, useEffectEvent, useMemo, useState } from 'react';
import { invoke, listen } from '../../api/tauri';
import { actionOf, keyTrigger, onSuffix, sameTrigger, triggerLabel, useActionCatalog, type Action, type InputBinding, type InputBindings, type InputTrigger } from '../../api/input';
import { Icon } from '../../ui/Icons';
import { useMacros } from './macros/useMacros';
import MacroSettings from './macros/MacroSettings';
import ActionLog from './ActionLog';

type Devices = { midi: string[]; stream_decks: string[]; hid: number };
type Row = { key: string; label: string; action: Action; stateful: boolean };
type Mode = 'toggle' | 'on' | 'off';

const sameAction = (a: Action, b: Action) => a.action === b.action && ('macro_id' in a ? 'macro_id' in b && a.macro_id === b.macro_id : true);

export default function ControlsSettings({ bindings }: { bindings: InputBindings | null }) {
  const catalog = useActionCatalog();
  const { macros, save: saveMacros, error: macroError } = useMacros();
  const [learning, setLearning] = useState<Row | null>(null);
  const [modes, setModes] = useState<Record<string, Mode>>({});
  const [devices, setDevices] = useState<Devices>({ midi: [], stream_decks: [], hid: 0 });
  const [hid, setHid] = useState(false);
  const [message, setMessage] = useState('');
  const [error, setError] = useState('');
  useEffect(() => {
    const load = () => void invoke<Devices>('get_input_devices').then(setDevices).catch(() => {});
    load();
    void invoke<boolean>('get_hid_enabled').then(setHid).catch(() => {});
    const timer = window.setInterval(load, 3000);
    return () => window.clearInterval(timer);
  }, []);

  const rows = useMemo<Row[]>(() => [
    ...catalog.filter(info => info.params.length === 0).map(info => ({ key: info.id, label: info.label, action: { action: info.id } as Action, stateful: info.stateful })),
    ...macros.map(macro => ({ key: `macro:${macro.id}`, label: `Run macro: ${macro.name}`, action: { action: 'run_macro', macro_id: macro.id } as Action, stateful: false })),
  ], [catalog, macros]);
  const labelOf = (action: Action) => rows.find(row => sameAction(row.action, action))?.label ?? action.action;

  const save = async (next: InputBindings) => {
    setError('');
    try { await invoke('set_input_bindings', { bindings: next }); } catch (e) { setError(String(e)); }
  };
  const bind = useEffectEvent(async (row: Row, trigger: InputTrigger) => {
    if (!bindings) return;
    const mode = modes[row.key] ?? 'toggle';
    const action = row.stateful && mode !== 'toggle' ? { ...row.action, on: mode === 'on' } as Action : row.action;
    const previous = bindings.bindings.find(b => sameTrigger(b.trigger, trigger));
    setMessage(previous && !sameAction(actionOf(previous), action) ? `${triggerLabel(trigger)} moved from ${labelOf(actionOf(previous))} to ${row.label}.` : `${triggerLabel(trigger)} now does ${row.label}${onSuffix(action)}.`);
    await save({ ...bindings, bindings: [...bindings.bindings.filter(b => !sameTrigger(b.trigger, trigger)), { trigger, ...action } as InputBinding] });
  });

  useEffect(() => {
    if (!learning) return;
    let disposed = false;
    let cleanup: (() => void) | undefined;
    const finish = (trigger: InputTrigger | null) => {
      if (disposed) return;
      disposed = true;
      setLearning(null);
      void invoke('learn_input', { learning: false });
      if (trigger) void bind(learning, trigger);
    };
    const onKey = (event: KeyboardEvent) => {
      event.preventDefault();
      event.stopPropagation();
      if (event.key === 'Escape' && !event.shiftKey) { finish(null); return; }
      if (['Control', 'Shift', 'Alt', 'Meta'].includes(event.key)) return;
      finish(keyTrigger(event));
    };
    window.addEventListener('keydown', onKey, true);
    void invoke('learn_input', { learning: true });
    void listen<InputTrigger>('input:learned', ({ payload }) => finish(payload)).then(unlisten => { if (disposed) unlisten(); else cleanup = unlisten; });
    return () => { disposed = true; window.removeEventListener('keydown', onKey, true); cleanup?.(); void invoke('learn_input', { learning: false }); };
  }, [learning]);

  const setHidEnabled = (enabled: boolean) => { setHid(enabled); void invoke('set_hid_enabled', { enabled }).catch(e => setError(String(e))); };

  if (!bindings) return <div className="settings-fields"><p>Loading controls…</p></div>;
  return <div className="settings-fields controls-settings">
    {(error || macroError) && <p role="alert" className="ui-error">{error || macroError}</p>}
    <fieldset className="controls-bindings"><legend>Actions</legend>
      <p className="controls-help">Every key, clicker, MIDI note, Stream Deck key, USB pedal, OSC message and phone button runs one of these actions. Keys work while the operator window is focused and no dialog is open (typing in a field never triggers them). Presenter clickers usually send Page Up / Page Down.</p>
      {rows.map(row => <div className="control-row" key={row.key}>
        <span className="control-action">{row.label}</span>
        <span className="control-triggers">
          {row.stateful && <select className="control-mode" aria-label={`${row.label}: what a new key does`} value={modes[row.key] ?? 'toggle'} onChange={e => setModes({ ...modes, [row.key]: e.target.value as Mode })}><option value="toggle">Switch</option><option value="on">Turn on</option><option value="off">Turn off</option></select>}
          {bindings.bindings.filter(b => sameAction(actionOf(b), row.action)).map(b => <span className="control-chip" key={JSON.stringify(b.trigger)}>{triggerLabel(b.trigger)}{onSuffix(actionOf(b))}<button aria-label={`Remove ${triggerLabel(b.trigger)} from ${row.label}`} onClick={() => void save({ ...bindings, bindings: bindings.bindings.filter(x => !sameTrigger(x.trigger, b.trigger)) })}><Icon name="close"/></button></span>)}
        </span>
        <button className={learning?.key === row.key ? 'is-learning' : ''} onClick={() => setLearning(learning?.key === row.key ? null : row)}>{learning?.key === row.key ? 'Press a key or button… (Esc cancels)' : 'Add'}</button>
      </div>)}
      {message && <small role="status">{message}</small>}
      <button onClick={() => void invoke('reset_input_bindings').then(() => setMessage('The default keys are back.')).catch(e => setError(String(e)))}>Reset to the default keys</button>
    </fieldset>
    <fieldset><legend>Devices</legend>
      <small>MIDI inputs: {devices.midi.length ? devices.midi.join(', ') : 'none connected'}</small>
      <small>Stream Decks: {devices.stream_decks.length ? devices.stream_decks.join(', ') : 'none connected'}</small>
      <label className="setting-check"><input type="checkbox" checked={hid} onChange={e => setHidEnabled(e.target.checked)}/>Read buttons from USB pedals and button boxes</label>
      <small>{hid ? `${devices.hid} USB device${devices.hid === 1 ? '' : 's'} open. Keyboards and mice are never read here; a pedal that acts as a keyboard already works as a key.` : 'Off. Turn it on if a foot pedal or button box does not work as a key.'}</small>
      <small>Devices connected later are found within a few seconds. To bind one, press Add, then the controller's key or pad.</small>
    </fieldset>
    <MacroSettings macros={macros} catalog={catalog} onSave={saveMacros}/>
    <ActionLog/>
  </div>;
}
