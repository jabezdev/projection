import { useRef, type KeyboardEvent, type PointerEvent } from 'react';

const MIN_SLIDES = 300;
const MIN_FINDER = 560;

export function useSplit(width: number, onWidth: (width: number) => void) {
  const box = useRef<HTMLDivElement>(null);
  const clamp = (value: number) => {
    const total = box.current?.getBoundingClientRect().width ?? 1200;
    return Math.round(Math.max(MIN_SLIDES, Math.min(total - MIN_FINDER, value)));
  };
  const start = (e: PointerEvent<HTMLElement>) => {
    if (e.button !== 0 || !box.current) return;
    e.preventDefault();
    const right = box.current.getBoundingClientRect().right;
    const move = (event: globalThis.PointerEvent) => onWidth(clamp(right - event.clientX));
    const stop = () => { window.removeEventListener('pointermove', move); window.removeEventListener('pointerup', stop); document.body.classList.remove('is-resizing'); };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', stop);
    document.body.classList.add('is-resizing');
  };
  const keys = (e: KeyboardEvent<HTMLElement>) => {
    if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
    e.preventDefault();
    onWidth(clamp(width + (e.key === 'ArrowLeft' ? 40 : -40)));
  };
  const column = `max(${MIN_SLIDES}px, min(${width}px, calc(100% - ${MIN_FINDER}px)))`;
  return { box, column, start, keys };
}
