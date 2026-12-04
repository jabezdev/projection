import { useEffect, useState } from 'react';
import type { MotionState, MotionTemplate } from '../../api/motion';

export type Phase = 'in' | 'hold' | 'out' | 'done';

function length(template: MotionTemplate | undefined, region: MotionState['region']) {
  if (region === 'in') return template?.durationIn ?? 0;
  if (region === 'out') return template?.durationOut ?? 0;
  if (region === 'update') return template?.durationUpdate ?? 0;
  return 0;
}

function phaseAt(motion: MotionState, template: MotionTemplate | undefined, now: number): Phase {
  if (motion.region === 'hold') return 'hold';
  const ended = now - motion.region_started_ms >= length(template, motion.region) * 1000;
  if (motion.region === 'out') return ended ? 'done' : 'out';
  if (motion.region === 'update') return 'hold';
  return ended ? 'hold' : 'in';
}

export function useMotionPhase(motion: MotionState | null, template: MotionTemplate | undefined): Phase | null {
  const [now, setNow] = useState(() => Date.now());
  const ends = motion ? motion.region_started_ms + length(template, motion.region) * 1000 : 0;
  useEffect(() => {
    const timer = setTimeout(() => setNow(Date.now()), Math.max(0, ends - Date.now()) + 20);
    return () => clearTimeout(timer);
  }, [ends]);
  return motion?.theme_id ? phaseAt(motion, template, now) : null;
}
