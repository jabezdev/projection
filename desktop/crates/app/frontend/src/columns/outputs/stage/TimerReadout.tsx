import { Icon } from '../../../ui/Icons';
import { formatTimer } from './formatTimer';
import type { StageTimer } from './useStageTimer';

export default function TimerReadout({ timer }: { timer: StageTimer }) {
  const { remaining, running, busy, act, active, kind } = timer;
  const tone = remaining == null || kind === 'up' ? '' : remaining <= 0 ? ' is-over' : remaining <= 120_000 ? ' is-near' : '';
  const status = remaining == null ? 'Ready' : running ? 'Running' : 'Paused';
  return <div className="stage-readout">
    {active && <div className="stage-transport" role="group" aria-label="Timer controls">
      {kind !== 'to_time' && <button disabled={busy} aria-label={running ? 'Pause timer' : 'Resume timer'} title={running ? 'Pause' : 'Resume'} onClick={() => void act(running ? { type: 'pause' } : { type: 'resume' })}><Icon name={running ? 'pause' : 'play'}/></button>}
      <button disabled={busy} aria-label="One minute less" title="One minute less" onClick={() => void act({ type: 'adjust', delta_ms: -60_000 })}>−1m</button>
      <button disabled={busy} aria-label="One minute more" title="One minute more" onClick={() => void act({ type: 'adjust', delta_ms: 60_000 })}>+1m</button>
      <button disabled={busy} aria-label="Stop timer" title="Stop" onClick={() => void act({ type: 'clear' })}><Icon name="stop"/></button>
    </div>}
    <span className="stage-timer-state sr-only">{status}</span>
    <output className={`stage-clock${tone}`} title={status} aria-label="Stage timer" aria-live="off">{remaining == null ? '–:––' : formatTimer(remaining)}</output>
  </div>;
}
