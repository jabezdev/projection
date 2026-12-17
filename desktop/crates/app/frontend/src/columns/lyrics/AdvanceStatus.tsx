import type { ProgramState } from '../../api/useEngine';
import { runCommand } from '../../api/running';
import { useSecondsLeft } from './useSecondsLeft';

type Props = { program: ProgramState | null; onError: (message: string) => void };

export default function AdvanceStatus({ program, onError }: Props) {
  const left = useSecondsLeft(program?.timers_held ? undefined : program?.advance_at_ms);
  const held = !!program?.timers_held;
  if (!held && left === null) return null;
  const toggle = () => void runCommand({ type: 'set_timers_held', payload: { held: !held } }).catch(e => onError(String(e)));
  return <div className={`advance-status${held ? ' is-held' : ''}`} role="status">
    <span>{held ? 'Timers held' : `Moves on in ${left} s`}</span>
    <button onClick={toggle} title={held ? 'Let timed items move on again' : 'Stop timed items from moving on until you resume'}>{held ? 'Resume' : 'Hold'}</button>
  </div>;
}
