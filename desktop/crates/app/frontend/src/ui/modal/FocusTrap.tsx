import { useLayoutEffect, useRef, type KeyboardEvent, type MouseEventHandler, type ReactNode } from 'react';

const FOCUSABLE = 'a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex="-1"])';

type Props = { children: ReactNode; className?: string; onKeyDown?: (e: KeyboardEvent<HTMLDivElement>) => void; onMouseDown?: MouseEventHandler<HTMLDivElement> };

export function FocusTrap({ children, className, onKeyDown, onMouseDown }: Props) {
  const box = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const previous = document.activeElement as HTMLElement | null;
    const root = box.current;
    if (root && !root.contains(document.activeElement)) (root.querySelector<HTMLElement>('[autofocus]') ?? root.querySelector<HTMLElement>(FOCUSABLE))?.focus({ preventScroll: true });
    return () => { if (previous?.isConnected) previous.focus({ preventScroll: true }); };
  }, []);
  return <div ref={box} className={className} onMouseDown={onMouseDown} onKeyDown={e => {
    onKeyDown?.(e);
    if (e.key !== 'Tab' || e.defaultPrevented || !box.current) return;
    const all = [...box.current.querySelectorAll<HTMLElement>(FOCUSABLE)].filter(el => !el.closest('[inert]') && (el.offsetParent !== null || el === document.activeElement));
    const dialogs = [...box.current.querySelectorAll<HTMLElement>('[role=alertdialog]')];
    const scope = dialogs.length ? all.filter(el => dialogs.at(-1)!.contains(el)) : all;
    if (!scope.length) return;
    const first = scope[0], last = scope[scope.length - 1];
    if (e.shiftKey && (document.activeElement === first || !scope.includes(document.activeElement as HTMLElement))) { e.preventDefault(); last.focus(); }
    else if (!e.shiftKey && (document.activeElement === last || !scope.includes(document.activeElement as HTMLElement))) { e.preventDefault(); first.focus(); }
  }}>{children}</div>;
}
