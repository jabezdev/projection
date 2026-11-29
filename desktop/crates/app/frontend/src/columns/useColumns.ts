import { useEffect, useRef, useState, type CSSProperties } from 'react';
import { DEFAULT, DIVIDERS, loadSaved, resized, save, template, widths, type Fractions } from './columnWidths';
import { useMaximized } from './useMaximized';

export function useColumns() {
  const maximized = useMaximized();
  const [fractions, setFractions] = useState<Fractions>(DEFAULT);
  const [available, setAvailable] = useState(0);
  const panesRef = useRef<HTMLDivElement>(null);
  const fractionsRef = useRef(fractions);
  const maximizedRef = useRef(maximized);
  const resizeFrame = useRef<number | null>(null);
  const resizeRef = useRef<{ index: number; x: number; fractions: Fractions } | null>(null);
  useEffect(() => { fractionsRef.current = fractions; }, [fractions]);
  useEffect(() => { maximizedRef.current = maximized; }, [maximized]);

  const [snappedFor, setSnappedFor] = useState<boolean | null>(null);
  if (maximized !== snappedFor) {
    setSnappedFor(maximized);
    if (maximized != null) setFractions(maximized ? loadSaved() ?? DEFAULT : DEFAULT);
  }

  useEffect(() => {
    const element = panesRef.current;
    if (!element) return;
    const observer = new ResizeObserver(() => setAvailable(Math.max(0, element.clientWidth - DIVIDERS)));
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  function commit(value: Fractions) {
    setFractions(value);
    if (maximizedRef.current) save(value);
  }

  const divider = {
    available,
    widths: widths(fractions, available),
    reset: () => commit(DEFAULT),
    start(index: number, x: number) {
      resizeRef.current = { index, x, fractions: fractionsRef.current };
      panesRef.current?.classList.add('is-resizing');
    },
    move(index: number, x: number) {
      const drag = resizeRef.current;
      if (!drag) return;
      const next = resized(drag.fractions, available, index, x - drag.x);
      fractionsRef.current = next;
      if (resizeFrame.current === null) resizeFrame.current = requestAnimationFrame(() => {
        resizeFrame.current = null;
        panesRef.current?.style.setProperty('--operator-columns', template(fractionsRef.current, available));
      });
      resizeRef.current = { index, x, fractions: next };
    },
    finish() {
      if (!resizeRef.current) return;
      if (resizeFrame.current !== null) cancelAnimationFrame(resizeFrame.current);
      resizeFrame.current = null;
      panesRef.current?.classList.remove('is-resizing');
      resizeRef.current = null;
      commit(fractionsRef.current);
    },
    nudge: (index: number, delta: number) => commit(resized(fractionsRef.current, available, index, delta)),
  };
  const panesStyle = { '--operator-columns': template(fractions, available), gridTemplateColumns: 'var(--operator-columns)' } as CSSProperties;
  return { panesRef, panesStyle, divider };
}

export type ColumnDividers = ReturnType<typeof useColumns>['divider'];
