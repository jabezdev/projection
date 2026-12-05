import { useState, type CSSProperties, type ReactNode } from 'react';
import { tallyClass, type Tally } from './layout';

export const H = ({ children }: { children: ReactNode }) => <h3 className="wf-h">{children}</h3>;
export const Muted = ({ children }: { children: ReactNode }) => <span className="wf-muted">{children}</span>;
export const Tag = ({ children, round }: { children: ReactNode; round?: boolean }) => <span className={`wf-tag${round ? ' is-round' : ''}`}>{children}</span>;
export const Note = ({ children }: { children: ReactNode }) => <div className="wf-note">{children}</div>;
export const Hr = () => <hr className="wf-hr"/>;

export function Lines({ n = 3, widths }: { n?: number; widths?: number[] }) {
  const w = widths ?? Array.from({ length: n }, (_, i) => [92, 78, 85, 60, 70][i % 5]);
  return <div className="wf-lines">{w.map((width, i) => <span key={i} style={{ width: `${width}%` }}/>)}</div>;
}

type PhProps = { label?: ReactNode; ratio?: string; w?: number | string; h?: number | string; grow?: boolean; tally?: Tally; onClick?: () => void };

export function Img({ label, ratio = '16 / 9', w, h, grow, tally, onClick }: PhProps) {
  const style: CSSProperties = { aspectRatio: h ? undefined : ratio, width: w, height: h, ...(grow && { flex: '1 1 0' }), ...(onClick && { cursor: 'pointer' }) };
  return <div className={`wf-ph${tallyClass(tally)}`} style={style} onClick={onClick}>
    <svg preserveAspectRatio="none" viewBox="0 0 100 100"><line x1="0" y1="0" x2="100" y2="100" stroke="#bbb" vectorEffect="non-scaling-stroke"/><line x1="100" y1="0" x2="0" y2="100" stroke="#bbb" vectorEffect="non-scaling-stroke"/></svg>
    {label && <span className="wf-ph-label">{label}</span>}
  </div>;
}

export function Output({ name, children, ratio = '16 / 9', w, grow }: { name: string; children?: ReactNode; ratio?: string; w?: number | string; grow?: boolean }) {
  return <div className="wf-screen" style={{ aspectRatio: ratio, width: w, ...(grow && { flex: '1 1 0' }) }}>
    <span className="wf-screen-tag">{name}</span>{children}
  </div>;
}

export function List({ items, active, onPick }: { items: ReactNode[]; active?: number; onPick?: (index: number) => void }) {
  return <div className="wf-list">{items.map((item, i) => <button key={i} className={`wf-list-item${i === active ? ' is-sel' : ''}`} onClick={() => onPick?.(i)}>{item}</button>)}</div>;
}

export function Pop({ label, children, right, up, small }: { label: ReactNode; children: ReactNode; right?: boolean; up?: boolean; small?: boolean }) {
  const [open, setOpen] = useState(false);
  return <span className="wf-pop">
    <button className={`wf-btn${small ? ' is-small' : ''}${open ? ' is-sel' : ''}`} onClick={() => setOpen(!open)}>{label}</button>
    {open && <div className={`wf-pop-body${right ? ' is-right' : ''}${up ? ' is-up' : ''}`} onClick={e => { if ((e.target as HTMLElement).closest('button')) setOpen(false); }}>{children}</div>}
  </span>;
}

export function Modal({ open, onClose, title, children, w = 520 }: { open: boolean; onClose: () => void; title: ReactNode; children: ReactNode; w?: number }) {
  if (!open) return null;
  return <div className="wf-modal-back" onClick={onClose}>
    <div className="wf-modal" style={{ width: w }} onClick={e => e.stopPropagation()}>
      <div className="wf-row wf-center"><span className="wf-h wf-grow">{title}</span><button className="wf-btn is-small" onClick={onClose}>✕</button></div>
      {children}
    </div>
  </div>;
}
