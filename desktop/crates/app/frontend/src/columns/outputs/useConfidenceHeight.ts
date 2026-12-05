import { useRef, useState, type CSSProperties } from 'react';

const KEY = 'palto.confidence.height';
const MIN = 48;
const read = () => { try { const value = Number(localStorage.getItem(KEY)); return value >= MIN ? value : null; } catch { return null; } };
const write = (value: number | null) => { try { if (value === null) localStorage.removeItem(KEY); else localStorage.setItem(KEY, String(Math.round(value))); } catch { return; } };

export function useConfidenceHeight() {
  const ref = useRef<HTMLDivElement>(null);
  const [height, setHeight] = useState(read);
  const drag = useRef<{ y: number; height: number } | null>(null);
  const style: CSSProperties | undefined = height === null ? undefined : { flex: `0 1 ${height}px` };
  const handle = {
    start: (y: number) => { drag.current = { y, height: ref.current?.offsetHeight ?? height ?? MIN }; },
    move: (y: number) => { if (drag.current) setHeight(Math.max(MIN, drag.current.height + y - drag.current.y)); },
    finish: () => {
      if (!drag.current) return;
      drag.current = null;
      const actual = ref.current?.offsetHeight ?? height;
      const value = actual === null || height === null ? null : Math.min(height, actual);
      setHeight(value);
      write(value);
    },
    nudge: (by: number) => { const value = Math.max(MIN, (ref.current?.offsetHeight ?? MIN) + by); setHeight(value); write(value); },
    fill: () => { setHeight(null); write(null); },
  };
  return { ref, height, style, handle };
}

export type PreviewResize = ReturnType<typeof useConfidenceHeight>['handle'];
