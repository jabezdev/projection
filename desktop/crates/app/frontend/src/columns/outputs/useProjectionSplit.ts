import { useCallback, useLayoutEffect, useRef, useState } from 'react';

const KEY = 'palto.projection.share';
const MIN_PROJECTION = 120;
const MIN_LOWER = 260;
const read = () => { try { const value = Number(localStorage.getItem(KEY)); return value > 0 && value < 1 ? value : null; } catch { return null; } };
const write = (value: number | null) => { try { if (value === null) localStorage.removeItem(KEY); else localStorage.setItem(KEY, String(value)); } catch { return; } };
const clamp = (value: number, low: number, high: number) => Math.max(low, Math.min(high, value));

export function useProjectionSplit(aspect: number) {
  const splitRef = useRef<HTMLDivElement>(null);
  const panelRef = useRef<HTMLElement>(null);
  const stageRef = useRef<HTMLDivElement>(null);
  const [room, setRoom] = useState({ total: 0, natural: 0 });
  const [share, setShare] = useState(read);
  const drag = useRef<{ y: number; height: number } | null>(null);

  useLayoutEffect(() => {
    const split = splitRef.current, panel = panelRef.current, stage = stageRef.current;
    if (!split || !panel || !stage) return;
    const measure = () => {
      const chrome = panel.offsetHeight - stage.offsetHeight;
      const natural = Math.ceil(chrome + stage.clientWidth / aspect);
      const total = split.clientHeight;
      setRoom(old => old.total === total && old.natural === natural ? old : { total, natural });
    };
    const observer = new ResizeObserver(measure);
    observer.observe(split);
    observer.observe(stage);
    measure();
    return () => observer.disconnect();
  }, [aspect]);

  const most = Math.max(MIN_PROJECTION, Math.min(room.natural, room.total - MIN_LOWER - 1));
  const height = room.total ? clamp(share === null ? room.natural : share * room.total, MIN_PROJECTION, most) : undefined;

  const settle = useCallback((next: number) => {
    const value = next >= most - 2 ? null : next / room.total;
    setShare(value);
    write(value);
  }, [most, room.total]);

  return {
    splitRef, panelRef, stageRef, height, most,
    start: (y: number) => { drag.current = { y, height: height ?? 0 }; },
    move: (y: number) => { if (drag.current && room.total) setShare(clamp(drag.current.height + y - drag.current.y, MIN_PROJECTION, most) / room.total); },
    finish: () => { if (!drag.current) return; drag.current = null; if (height !== undefined) settle(height); },
    nudge: (by: number) => { if (height !== undefined) settle(clamp(height + by, MIN_PROJECTION, most)); },
    reset: () => { setShare(null); write(null); },
    min: MIN_PROJECTION,
  };
}

export type ProjectionSplit = ReturnType<typeof useProjectionSplit>;
