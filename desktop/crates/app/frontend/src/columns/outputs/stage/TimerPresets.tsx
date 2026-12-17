import { useId, useState } from 'react';
import { Icon } from '../../../ui/Icons';
import type { StageTimer } from './useStageTimer';

const PRESETS = [1, 3, 5, 10, 15, 20, 30, 60];
const presetLabel = (minutes: number) => minutes % 60 ? `${minutes}m` : `${minutes / 60}hr`;

export default function TimerPresets({ timer }: { timer: StageTimer }) {
  const minutesId = useId();
  const [minutes, setMinutes] = useState('');
  const { busy, act, duration } = timer;
  const activePreset = timer.kind === 'down' ? PRESETS.find(p => p * 60_000 === duration) : undefined;
  const customActive = timer.kind === 'down' && duration != null && activePreset == null;
  const customDuration = Number(minutes) * 60_000;
  const valid = Number.isSafeInteger(customDuration) && customDuration > 0;
  return <div className="stage-timer-rail" role="group" aria-label="Timer presets">
    <div className="stage-timer-setup">
      {PRESETS.map(p => <button className={`stage-preset${p === activePreset ? ' is-active' : ''}`} disabled={busy} key={p} aria-pressed={p === activePreset} aria-label={`Start ${presetLabel(p)} timer`} onClick={() => void act({ type: 'start', duration_ms: p * 60_000 })}>{presetLabel(p)}</button>)}
      <form className={`stage-custom${customActive ? ' is-active' : ''}`} onSubmit={e => { e.preventDefault(); if (valid) void act({ type: 'start', duration_ms: customDuration }); }}>
        <input id={minutesId} aria-label="Custom timer minutes" placeholder="Custom" inputMode="numeric" autoComplete="off" value={minutes} onChange={e => setMinutes(e.target.value.replace(/\D/g, ''))}/>
        <span aria-hidden="true">m</span>
        <button type="submit" disabled={!valid || busy} aria-label="Start custom timer" title="Start custom timer"><Icon name="play"/></button>
      </form>
    </div>
  </div>;
}
