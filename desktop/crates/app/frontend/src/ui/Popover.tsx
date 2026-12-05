import { useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import { createPortal } from 'react-dom';

type Props = {
  label: string; title?: string; className: string; trigger: ReactNode; panelClass: string; align?: 'left' | 'right';
  children: (close: () => void) => ReactNode;
};

export default function Popover({ label, title, className, trigger, panelClass, align = 'left', children }: Props) {
  const [open, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const close = (focus = false) => { setOpen(false); if (focus) button.current?.focus({ preventScroll: true }); };

  useLayoutEffect(() => {
    if (!open || !panel.current) return;
    const box = panel.current.getBoundingClientRect();
    const anchor = button.current!.getBoundingClientRect();
    const left = align === 'right' ? anchor.right - box.width : anchor.left;
    panel.current.style.top = `${Math.max(8, Math.min(anchor.bottom + 4, window.innerHeight - box.height - 8))}px`;
    panel.current.style.left = `${Math.max(8, Math.min(left, window.innerWidth - box.width - 8))}px`;
    const away = (event: PointerEvent) => { if (!panel.current?.contains(event.target as Node) && !button.current?.contains(event.target as Node)) setOpen(false); };
    const escape = (event: KeyboardEvent) => { if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); close(true); } };
    const scroll = (event: Event) => { if (!panel.current?.contains(event.target as Node)) setOpen(false); };
    document.addEventListener('pointerdown', away);
    document.addEventListener('keydown', escape, true);
    window.addEventListener('scroll', scroll, true);
    return () => { document.removeEventListener('pointerdown', away); document.removeEventListener('keydown', escape, true); window.removeEventListener('scroll', scroll, true); };
  }, [open, align]);

  return <>
    <button ref={button} className={className} aria-label={label} title={title ?? label} aria-haspopup="dialog" aria-expanded={open} onClick={() => setOpen(!open)}>{trigger}</button>
    {open && createPortal(<div ref={panel} className={`ui-popover ${panelClass}`} role="dialog" aria-label={label} data-covers-monitors="">{children(() => setOpen(false))}</div>, document.body)}
  </>;
}
