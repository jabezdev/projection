import { useEffect, useState } from 'react';
import { invoke, isTauri, listen } from './tauri';
import type { MotionState } from './motion';

const command = (type: string, payload?: unknown) => invoke('engine_command', { command: payload === undefined ? { type } : { type, payload } });

export const motionPlay = () => command('motion_play');
export const motionNext = () => command('motion_next');
export const motionOut = () => command('motion_out');
export const motionUpdate = (fields: Record<string, string>) => command('motion_update', { fields });

type ProgramEvent = { type: string; payload: { program_state?: { motion?: MotionState } } };

export function useMotionState(): MotionState | null {
  const [motion, setMotion] = useState<MotionState | null>(null);
  useEffect(() => {
    if (!isTauri()) return;
    let disposed = false;
    let cleanup: (() => void) | undefined;
    void listen<ProgramEvent>('engine:event', ({ payload }) => {
      if (!disposed && payload.type === 'program_changed') setMotion(payload.payload.program_state?.motion ?? null);
    }).then(unlisten => { if (disposed) unlisten(); else cleanup = unlisten; });
    void invoke<{ program_state: { motion?: MotionState } }>('get_engine_snapshot').then(s => { if (!disposed) setMotion(old => old ?? s.program_state.motion ?? null); }).catch(() => {});
    return () => { disposed = true; cleanup?.(); };
  }, []);
  return motion;
}
