import { useEffect, useState } from 'react';
import { timerRemaining, type StageState, type TimerAction } from '../../../api/useEngine';
import { stageCommand } from './stageCommand';

export function useStageTimer(stage: StageState | undefined, onError: (message: string) => void) {
  const [now, setNow] = useState(Date.now);
  const [busy, setBusy] = useState(false);
  const running = stage?.timer?.running_since_ms != null;
  useEffect(() => {
    if (!running) return;
    const first = window.setTimeout(() => setNow(Date.now()), 0);
    const tick = window.setInterval(() => setNow(Date.now()), 250);
    return () => { window.clearTimeout(first); window.clearInterval(tick); };
  }, [running]);
  const remaining = stage?.timer ? timerRemaining(stage.timer, now) : null;
  const act = async (action: TimerAction) => {
    if (busy) return;
    setBusy(true);
    try { await stageCommand({ type: 'stage_timer', payload: { action } }); }
    catch (e) { onError(String(e)); }
    finally { setBusy(false); }
  };
  return { remaining, running, busy, act, duration: stage?.timer?.duration_ms, active: !!stage?.timer, kind: stage?.timer?.kind ?? 'down' };
}

export type StageTimer = ReturnType<typeof useStageTimer>;
