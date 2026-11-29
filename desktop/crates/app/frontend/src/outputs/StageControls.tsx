import { useEffect, useId, useRef, useState } from 'react';
import { invoke } from '../api/tauri';
import { timerRemaining, type StageState, type TimerAction } from '../api/useEngine';
import { formatTimer } from './stage';
import { Icon } from '../ui/Icons';

const PRESETS = [1, 3, 5, 10, 15, 20, 30, 60];
const presetLabel = (minutes: number) => minutes % 60 ? `${minutes}m` : `${minutes / 60}hr`;
const command = (payload: { type: 'stage_timer'; payload: { action: TimerAction } } | { type: 'set_stage_message'; payload: { text: string } }) => invoke('engine_command', { command: payload });

export default function StageControls({ stage, onError }: { stage?: StageState; onError: (message: string) => void }) {
  const minutesId = useId();
  const [now, setNow] = useState(Date.now);
  const [minutes, setMinutes] = useState('');
  const live = stage?.message ?? '';
  const [message, setMessage] = useState(live);
  const [seen, setSeen] = useState(live);
  const [editing, setEditing] = useState(false);
  const [intent, setIntent] = useState<boolean | null>(null);
  const shown = intent ?? !!live;
  const queued = useRef<string | null>(null);
  const sending = useRef(false);
  const [timerBusy, setTimerBusy] = useState(false);
  const running = stage?.timer?.running_since_ms != null;
  useEffect(() => {
    if (!running) return;
    const first = window.setTimeout(() => setNow(Date.now()), 0);
    const tick = window.setInterval(() => setNow(Date.now()), 250);
    return () => { window.clearTimeout(first); window.clearInterval(tick); };
  }, [running]);
  const remaining = stage?.timer ? timerRemaining(stage.timer, now) : null;
  const tone = remaining == null ? '' : remaining <= 0 ? ' is-over' : remaining <= 120_000 ? ' is-near' : '';
  const timerStatus = remaining == null ? 'Ready' : running ? 'Running' : 'Paused';
  const activeDuration = stage?.timer?.duration_ms;
  const activePreset = PRESETS.find(p => p * 60_000 === activeDuration);
  const customActive = activeDuration != null && activePreset == null;
  const customDuration = Number(minutes) * 60_000;
  const validDuration = Number.isSafeInteger(customDuration) && customDuration > 0;
  const act = async (action: TimerAction) => {
    if (timerBusy) return;
    setTimerBusy(true);
    try { await command({ type: 'stage_timer', payload: { action } }); }
    catch (e) { onError(String(e)); }
    finally { setTimerBusy(false); }
  };
  if (live !== seen) {
    setSeen(live);
    setIntent(null);
    if (live && !editing) setMessage(live);
  }
  const send = async (text: string) => {
    queued.current = text.trim();
    if (sending.current) return;
    sending.current = true;
    try {
      while (queued.current !== null) {
        const next = queued.current;
        queued.current = null;
        await command({ type: 'set_stage_message', payload: { text: next } });
      }
    } catch (e) { queued.current = null; setIntent(null); onError(String(e)); }
    finally { sending.current = false; }
  };
  const publish = (text: string) => {
    setIntent(!!text.trim());
    void send(text);
  };
  const edit = (text: string) => {
    setMessage(text);
    if (shown) publish(text);
  };
  const toggle = () => {
    if (shown) publish('');
    else if (message.trim()) publish(message);
  };
  const clear = () => {
    setMessage('');
    if (shown) publish('');
  };
  return <section className="output-panel stage-panel" aria-label="Timer and notes">
    <header className="output-bar stage-header">
      <h2>Timer and notes</h2>
      <div className="stage-readout">
        {stage?.timer && <div className="stage-transport" role="group" aria-label="Timer controls">
          <button disabled={timerBusy} aria-label={running ? 'Pause timer' : 'Resume timer'} title={running ? 'Pause' : 'Resume'} onClick={() => void act(running ? { type: 'pause' } : { type: 'resume' })}><Icon name={running ? 'pause' : 'play'}/></button>
          <button disabled={timerBusy} aria-label="One minute less" title="One minute less" onClick={() => void act({ type: 'adjust', delta_ms: -60_000 })}>−1m</button>
          <button disabled={timerBusy} aria-label="One minute more" title="One minute more" onClick={() => void act({ type: 'adjust', delta_ms: 60_000 })}>+1m</button>
          <button disabled={timerBusy} aria-label="Stop timer" title="Stop" onClick={() => void act({ type: 'clear' })}><Icon name="stop"/></button>
        </div>}
        <span className="stage-timer-state sr-only">{timerStatus}</span>
        <output className={`stage-clock${tone}`} title={timerStatus} aria-label="Stage timer" aria-live="off">{remaining == null ? '–:––' : formatTimer(remaining)}</output>
      </div>
    </header>
    <div className="stage-console">
      <div className="stage-timer-rail" role="group" aria-label="Timer presets">
        <div className="stage-timer-setup">
          {PRESETS.map(p => <button className={`stage-preset${p === activePreset ? ' is-active' : ''}`} disabled={timerBusy} key={p} aria-pressed={p === activePreset} aria-label={`Start ${presetLabel(p)} timer`} onClick={() => void act({ type: 'start', duration_ms: p * 60_000 })}>{presetLabel(p)}</button>)}
          <form className={`stage-custom${customActive ? ' is-active' : ''}`} onSubmit={e => { e.preventDefault(); if (validDuration) void act({ type: 'start', duration_ms: customDuration }); }}>
            <input id={minutesId} aria-label="Custom timer minutes" placeholder="Custom" inputMode="numeric" autoComplete="off" value={minutes} onChange={e => setMinutes(e.target.value.replace(/\D/g, ''))}/>
            <span aria-hidden="true">m</span>
            <button type="submit" disabled={!validDuration || timerBusy} aria-label="Start custom timer" title="Start custom timer"><Icon name="play"/></button>
          </form>
        </div>
      </div>
      <div className={`stage-note-card${shown ? ' is-live' : ''}`}>
        <form className="stage-note-compose" onSubmit={e => { e.preventDefault(); toggle(); }}>
          <input aria-label="Message for the stage" placeholder="Note to the stage…" autoComplete="off" value={message} onFocus={() => setEditing(true)} onBlur={() => setEditing(false)} onChange={e => edit(e.target.value)}/>
          <button className="stage-note-clear" type="button" disabled={!message} aria-label="Clear note" title="Clear note" onClick={clear}><Icon name="close"/></button>
          <button className={`stage-note-send${shown ? ' is-live' : ''}`} type="submit" disabled={!shown && !message.trim()} title={shown ? 'Hide from the stage (Enter)' : 'Show on the stage (Enter)'}>{shown ? 'Hide' : 'Show'}</button>
        </form>
        <span className="sr-only" role="status">{shown ? 'Note on stage' : ''}</span>
      </div>
    </div>
  </section>;
}
