import type { StageState } from '../../../api/useEngine';
import TimerReadout from './TimerReadout';
import TimerPresets from './TimerPresets';
import TimerModes from './TimerModes';
import StageNote from './StageNote';
import { useStageTimer } from './useStageTimer';
import { useStageNote } from './useStageNote';

export default function StageTools({ stage, onError }: { stage?: StageState; onError: (message: string) => void }) {
  const timer = useStageTimer(stage, onError);
  const note = useStageNote(stage, onError);
  return <div className="stage-tools" role="group" aria-label="Timer and notes">
    <div className="stage-timer-row"><TimerReadout timer={timer}/></div>
    <TimerPresets timer={timer}/>
    <TimerModes timer={timer}/>
    <StageNote note={note}/>
  </div>;
}
