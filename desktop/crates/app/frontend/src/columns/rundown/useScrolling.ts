import { useEffect, type RefObject } from 'react';

export function useScrolling(list: RefObject<HTMLElement | null>) {
  useEffect(() => {
    const element = list.current;
    if (!element) return;
    let timer: number | undefined;
    const onScroll = () => {
      if (timer === undefined) element.dataset.scrolling = '';
      window.clearTimeout(timer);
      timer = window.setTimeout(() => { timer = undefined; delete element.dataset.scrolling; }, 140);
    };
    element.addEventListener('scroll', onScroll, { passive: true });
    return () => { element.removeEventListener('scroll', onScroll); window.clearTimeout(timer); };
  }, [list]);
}
