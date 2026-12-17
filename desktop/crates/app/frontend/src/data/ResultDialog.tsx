import type { ReactNode } from 'react';
import Modal from '../ui/modal/Modal';

export type Group = { heading: string; items: string[] };
type Props = { title: string; lead?: ReactNode; groups?: Group[]; onClose: () => void; children?: ReactNode; closeLabel?: string };

export default function ResultDialog({ title, lead, groups = [], onClose, children, closeLabel = 'Close' }: Props) {
  return <Modal onDismiss={onClose}>
    <section className="compact-modal data-dialog" role="dialog" aria-modal="true" aria-label={title}>
      <header><h2>{title}</h2></header>
      {lead && <p className="data-lead">{lead}</p>}
      {groups.filter(g => g.items.length).map(g => <div className="data-group" key={g.heading}>
        <h3>{g.heading}</h3>
        <ul>{g.items.slice(0, 40).map((item, i) => <li key={i}>{item}</li>)}</ul>
        {g.items.length > 40 && <small>And {g.items.length - 40} more.</small>}
      </div>)}
      <div className="modal-actions">{children}<button autoFocus className={children ? undefined : 'primary-action'} onClick={onClose}>{closeLabel}</button></div>
    </section>
  </Modal>;
}
