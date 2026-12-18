import { Icon } from '../../../ui/Icons';
import { formatTimer } from './formatTimer';
import type { StageTimer } from './useStageTimer';
import { t } from '../../../i18n';

export default function TimerReadout({ timer }: { timer: StageTimer }) {
  const { remaining, running, busy, act, active } = timer;
  const tone = remaining == null ? '' : remaining <= 0 ? ' is-over' : remaining <= 120_000 ? ' is-near' : '';
  const status = remaining == null ? t("Ready") : running ? t("Running") : t("Paused");
  return <div className="stage-readout">
    {active && <div className="stage-transport" role="group" aria-label={t("Timer controls")}>
      <button disabled={busy} aria-label={running ? t("Pause timer") : t("Resume timer")} title={running ? t("Pause") : t("Resume")} onClick={() => void act(running ? { type: 'pause' } : { type: 'resume' })}><Icon name={running ? 'pause' : 'play'}/></button>
      <button disabled={busy} aria-label={t("One minute less")} title={t("One minute less")} onClick={() => void act({ type: 'adjust', delta_ms: -60_000 })}>{t("−1m")}</button>
      <button disabled={busy} aria-label={t("One minute more")} title={t("One minute more")} onClick={() => void act({ type: 'adjust', delta_ms: 60_000 })}>{t("+1m")}</button>
      <button disabled={busy} aria-label={t("Stop timer")} title={t("Stop")} onClick={() => void act({ type: 'clear' })}><Icon name="stop"/></button>
    </div>}
    <span className="stage-timer-state sr-only">{status}</span>
    <output className={`stage-clock${tone}`} title={status} aria-label={t("Stage timer")} aria-live="off">{remaining == null ? '–:––' : formatTimer(remaining)}</output>
  </div>;
}
