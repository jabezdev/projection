import { useCallback, useEffect, useRef } from 'react';

export function useLyricScroll() {
  const streamRef = useRef<HTMLDivElement>(null);
  const scrollToCue = useCallback((id: string, index = 0) => {
    const stream = streamRef.current;
    const article = stream?.querySelector<HTMLElement>(`[data-item-id="${id}"]`);
    if (article) article.style.contentVisibility = 'visible';
    const target = article?.querySelector<HTMLElement>(`[data-step-index="${index}"]`) || article;
    if (!stream || !target) return;
    stream.scrollTo({ top: stream.scrollTop + target.getBoundingClientRect().top - stream.getBoundingClientRect().top - (stream.clientHeight - target.clientHeight) / 2, behavior: 'instant' });
    if (article) requestAnimationFrame(() => { article.style.contentVisibility = ''; });
  }, []);
  useEffect(() => {
    const stream = streamRef.current;
    if (!stream) return;
    const observer = new ResizeObserver(() => stream.style.setProperty('--stream-height', `${stream.clientHeight}px`));
    observer.observe(stream);
    return () => observer.disconnect();
  }, []);
  return { streamRef, scrollToCue };
}
