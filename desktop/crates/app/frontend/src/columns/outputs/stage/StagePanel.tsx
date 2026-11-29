import type { StageState } from '../../../api/useEngine';
import TimerReadout from './TimerReadout';
import TimerPresets from './TimerPresets';
import StageNote from './StageNote';
import { useStageTimer } from './useStageTimer';
import { useStageNote } from './useStageNote';

export default function StagePanel({ stage, onError }: { stage?: StageState; onError: (message: string) => void }) {
  const timer = useStageTimer(stage, onError);
  const note = useStageNote(stage, onError);
  return <section className="output-panel stage-panel" aria-label="Timer and notes">
    <header className="output-bar stage-header">
      <h2>Timer and notes</h2>
      <TimerReadout timer={timer}/>
    </header>
    <div className="stage-console">
      <TimerPresets timer={timer}/>
      <StageNote note={note}/>
    </div>
  </section>;
}
