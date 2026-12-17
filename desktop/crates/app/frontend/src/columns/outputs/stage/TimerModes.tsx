import { useId, useState } from 'react';
import { Icon } from '../../../ui/Icons';
import { nextOccurrence } from './untilTime';
import type { StageTimer } from './useStageTimer';

export default function TimerModes({ timer }: { timer: StageTimer }) {
  const clockId = useId();
  const [clock, setClock] = useState('');
  const { busy, act, kind } = timer;
  const valid = /^\d{1,2}:\d{2}$/.test(clock);
  return <div className="stage-timer-modes" role="group" aria-label="Count up or to a time">
    <button className={`stage-preset${kind === 'up' ? ' is-active' : ''}`} type="button" disabled={busy} aria-pressed={kind === 'up'} title="Count up from zero" onClick={() => void act({ type: 'start_up' })}>Count up</button>
    <form className={`stage-custom${kind === 'to_time' ? ' is-active' : ''}`} onSubmit={e => { e.preventDefault(); const at = nextOccurrence(clock, Date.now()); if (at != null) void act({ type: 'start_to', target_ms: at }); }}>
      <label htmlFor={clockId}>Until</label>
      <input id={clockId} type="time" aria-label="Count down to this time of day" value={clock} onChange={e => setClock(e.target.value)}/>
      <button type="submit" disabled={!valid || busy} aria-label="Start counting to that time" title="Count down to that time"><Icon name="play"/></button>
    </form>
  </div>;
}
