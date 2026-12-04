import { useRef } from 'react';

export type ScrubSpec = { value: number; onChange(v: number): void; step?: number; min?: number; max?: number };

export function useScrub({ value, onChange, step = 1, min, max }: ScrubSpec) {
  const drag = useRef<{ x: number; v: number } | null>(null);
  const clamp = (v: number) => Math.min(max ?? Infinity, Math.max(min ?? -Infinity, v));
  const round = (v: number) => Math.round(v / (step / 10)) * (step / 10);
  return {
    onPointerDown(e: React.PointerEvent) {
      e.preventDefault();
      e.currentTarget.setPointerCapture(e.pointerId);
      drag.current = { x: e.clientX, v: value };
    },
    onPointerMove(e: React.PointerEvent) {
      if (drag.current) onChange(clamp(round(drag.current.v + (e.clientX - drag.current.x) * step * (e.shiftKey ? 0.1 : 1))));
    },
    onPointerUp() { drag.current = null; },
    clamp,
  };
}
