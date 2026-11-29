import { useEffect, useState, type RefObject } from 'react';

export function useCurrentVisible(list: RefObject<HTMLElement | null>, activeId: unknown, live: unknown, collapsed: unknown) {
  const [visible, setVisible] = useState(true);
  useEffect(() => {
    const root = list.current;
    const current = root?.querySelector<HTMLElement>('[data-current-anchor]');
    if (!root || !current) return;
    const observer = new IntersectionObserver(([entry]) => setVisible(entry.isIntersecting && entry.intersectionRatio >= .8), { root, threshold: [0, .8, 1] });
    observer.observe(current);
    return () => observer.disconnect();
  }, [list, activeId, live, collapsed]);
  return visible;
}
