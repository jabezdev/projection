import { useId, useLayoutEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from './Icons';

type Props = { label: string; disabled?: boolean; trigger?: ReactNode; className?: string; onOpen?: () => void; children: ReactNode };

export default function ActionMenu({ label, disabled, trigger, className = 'icon-button', onOpen, children }: Props) {
  const [position, setPosition] = useState<{ top: number; left: number } | null>(null);
  const button = useRef<HTMLButtonElement>(null);
  const menu = useRef<HTMLDivElement>(null);
  const id = useId();
  const close = (focus = false) => { setPosition(null); if (focus) button.current?.focus({ preventScroll: true }); };

  useLayoutEffect(() => {
    if (!position || !menu.current) return;
    const panel = menu.current;
    const place = () => {
      const box = panel.getBoundingClientRect();
      const anchor = button.current!.getBoundingClientRect();
      panel.style.top = `${Math.max(8, Math.min(anchor.bottom + 6, window.innerHeight - box.height - 8))}px`;
      panel.style.left = `${Math.max(8, Math.min(anchor.right - box.width, window.innerWidth - box.width - 8))}px`;
    };
    place();
    const observer = new ResizeObserver(place);
    observer.observe(panel);
    panel.querySelector<HTMLButtonElement>('[role=menuitem]:not(:disabled)')?.focus({ preventScroll: true });
    const away = (event: PointerEvent) => {
      if (!button.current?.contains(event.target as Node) && !panel.contains(event.target as Node)) setPosition(null);
    };
    const scroll = (event: Event) => { if (!panel.contains(event.target as Node)) setPosition(null); };
    const resize = () => setPosition(null);
    document.addEventListener('pointerdown', away);
    window.addEventListener('scroll', scroll, true);
    window.addEventListener('resize', resize);
    return () => {
      observer.disconnect();
      document.removeEventListener('pointerdown', away);
      window.removeEventListener('scroll', scroll, true);
      window.removeEventListener('resize', resize);
    };
  }, [position]);

  function keys(event: KeyboardEvent) {
    if (event.key === 'Escape' || event.key === 'Tab') {
      event.stopPropagation();
      if (event.key === 'Escape') event.preventDefault();
      close(true);
      return;
    }
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return;
    event.preventDefault(); event.stopPropagation();
    const buttons = [...(menu.current?.querySelectorAll<HTMLButtonElement>('[role=menuitem]:not(:disabled)') ?? [])];
    const index = buttons.indexOf(document.activeElement as HTMLButtonElement);
    const next = event.key === 'Home' ? 0 : event.key === 'End' ? buttons.length - 1 : (index + (event.key === 'ArrowDown' ? 1 : -1) + buttons.length) % buttons.length;
    buttons[next]?.focus();
  }

  function toggle() {
    if (position) { close(); return; }
    onOpen?.();
    const box = button.current!.getBoundingClientRect();
    setPosition({ top: box.bottom + 6, left: Math.max(8, box.right - 224) });
  }

  return <>
    <button ref={button} className={className} disabled={disabled} aria-label={label} title={label} aria-haspopup="menu" aria-expanded={!!position} aria-controls={position ? id : undefined}
      onClick={toggle} onKeyDown={event => { if (event.key === 'ArrowDown' && !position) { event.preventDefault(); event.stopPropagation(); toggle(); } }}>
      {trigger ?? <Icon name="more"/>}
    </button>
    {position && createPortal(<div ref={menu} id={id} style={position} className="rundown-action-menu" data-covers-monitors="" role="menu" aria-label={label} onKeyDown={keys}
      onClick={event => { if ((event.target as HTMLElement).closest('[role=menuitem]:not(:disabled)')) close(true); }}>{children}</div>, document.body)}
  </>;
}
