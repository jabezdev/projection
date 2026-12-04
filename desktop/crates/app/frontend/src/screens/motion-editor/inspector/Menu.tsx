import { useEffect, useRef, useState } from 'react';
import { Glyph } from '../glyphs';

type Item = { key: string; label: string };

export function MenuButton({ label, items, onPick, className = '' }: { label: string; items: Item[]; onPick(key: string): void; className?: string }) {
  const [open, setOpen] = useState<React.CSSProperties | null>(null);
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const close = (e: PointerEvent) => { if (!ref.current?.contains(e.target as Node)) setOpen(null); };
    window.addEventListener('pointerdown', close);
    return () => window.removeEventListener('pointerdown', close);
  }, [open]);
  function toggle() {
    if (open) return setOpen(null);
    const r = ref.current!.getBoundingClientRect();
    const h = items.length * 31 + 2;
    const top = r.bottom + h > window.innerHeight ? r.top - h : r.bottom;
    const left = Math.max(4, Math.min(r.left, window.innerWidth - 184));
    setOpen({ top, left });
  }
  return (
    <div className={`me-menu ${className}`} ref={ref}>
      <button className="me-menu-btn" aria-expanded={!!open} disabled={!items.length} onClick={toggle}><Glyph name="plus" size={13}/>{label}</button>
      {open && (
        <div className="me-menu-list" role="menu" style={open}>
          {items.map(i => <button key={i.key} role="menuitem" onClick={() => { setOpen(null); onPick(i.key); }}>{i.label}</button>)}
        </div>
      )}
    </div>
  );
}
