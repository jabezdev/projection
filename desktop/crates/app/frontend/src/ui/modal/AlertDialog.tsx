import type { ReactNode } from 'react';
import Modal from './Modal';

type Props = { label: string; message: ReactNode; onDismiss: () => void; children: ReactNode };

export default function AlertDialog({ label, message, onDismiss, children }: Props) {
  return <Modal onDismiss={onDismiss}>
    <section className="compact-modal confirm-modal" role="alertdialog" aria-modal="true" aria-label={label}>
      <p>{message}</p>
      <div className="modal-actions">{children}</div>
    </section>
  </Modal>;
}
