import { useEffect, useState } from 'react';
import type { MotionState } from '../../api/motion';

export type OnAir = { itemId: string; cueId: string } | null;

export function useGraphicOnAir(motion?: MotionState, graphicsOff = false): OnAir {
  const [now, setNow] = useState(() => Date.now());
  const outAt = motion?.region === 'out' ? undefined : motion?.out_at_ms;
  useEffect(() => {
    if (outAt === undefined) return;
    const timer = setTimeout(() => setNow(Date.now()), Math.max(0, outAt - Date.now()) + 20);
    return () => clearTimeout(timer);
  }, [outAt]);
  if (!motion?.theme_id || !motion.cue_id || !motion.item_id || graphicsOff || motion.region === 'out') return null;
  if (outAt !== undefined && Math.max(now, motion.region_started_ms) >= outAt) return null;
  return { itemId: motion.item_id, cueId: motion.cue_id };
}
