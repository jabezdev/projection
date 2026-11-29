import { useEffect, type RefObject } from 'react';

export function usePaneWidth(pane: RefObject<HTMLElement | null>) {
  useEffect(() => {
    const element = pane.current;
    if (!element) return;
    const observer = new ResizeObserver(([entry]) => {
      element.dataset.compact = String(entry.contentRect.width < 340);
      element.dataset.narrow = String(entry.contentRect.width < 250);
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, [pane]);
}
