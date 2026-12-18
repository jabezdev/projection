import type { StageState } from '../../../api/useEngine';
import TimerReadout from './TimerReadout';
import TimerPresets from './TimerPresets';
import StageNote from './StageNote';
import { useStageTimer } from './useStageTimer';
import { useStageNote } from './useStageNote';
import { t } from '../../../i18n';

export default function StageTools({ stage, onError }: { stage?: StageState; onError: (message: string) => void }) {
  const timer = useStageTimer(stage, onError);
  const note = useStageNote(stage, onError);
  return <div className="stage-tools" role="group" aria-label={t("Timer and notes")}>
    <div className="stage-timer-row"><TimerReadout timer={timer}/></div>
    <TimerPresets timer={timer}/>
    <StageNote note={note}/>
  </div>;
}
