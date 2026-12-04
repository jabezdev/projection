import { useEffect, useState } from 'react';
import type { MotionState, MotionTemplate } from '../../api/motion';

export type Phase = 'in' | 'hold' | 'out' | 'done';

function length(template: MotionTemplate | undefined, region: MotionState['region']) {
  if (region === 'in') return template?.durationIn ?? 0;
  if (region === 'out') return template?.durationOut ?? 0;
  if (region === 'update') return template?.durationUpdate ?? 0;
  return 0;
}

function effective(motion: MotionState, now: number): [MotionState['region'], number] {
  if (motion.out_at_ms !== undefined && motion.region !== 'out' && now >= motion.out_at_ms) return ['out', motion.out_at_ms];
  return [motion.region, motion.region_started_ms];
}

function phaseAt(motion: MotionState, template: MotionTemplate | undefined, now: number): Phase {
  const [region, started] = effective(motion, now);
  if (region === 'hold' || region === 'update') return 'hold';
  const ended = now - started >= length(template, region) * 1000;
  if (region === 'out') return ended ? 'done' : 'out';
  return ended ? 'hold' : 'in';
}

function nextChange(motion: MotionState, template: MotionTemplate | undefined, now: number) {
  const [region, started] = effective(motion, now);
  const marks = [started + length(template, region) * 1000, motion.out_at_ms ?? 0, (motion.out_at_ms ?? 0) + length(template, 'out') * 1000];
  return marks.filter(t => t > now).sort((a, b) => a - b)[0];
}

export function useMotionPhase(motion: MotionState | null | undefined, template: MotionTemplate | undefined): Phase | null {
  const [now, setNow] = useState(() => Date.now());
  const next = motion?.theme_id ? nextChange(motion, template, now) : undefined;
  useEffect(() => {
    const timer = setTimeout(() => setNow(Date.now()), next === undefined ? 0 : Math.max(0, next - Date.now()) + 20);
    return () => clearTimeout(timer);
  }, [next, motion]);
  return motion?.theme_id ? phaseAt(motion, template, now) : null;
}
