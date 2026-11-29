import type { KeyboardEvent, ReactNode } from 'react';
import { FocusTrap } from './FocusTrap';

type Props = { children: ReactNode; className?: string; onDismiss?: () => void; onKeyDown?: (e: KeyboardEvent<HTMLDivElement>) => void };

export default function Modal({ children, className = 'modal-backdrop', onDismiss, onKeyDown }: Props) {
  return <FocusTrap className={className} onMouseDown={e => { if (e.target === e.currentTarget) onDismiss?.(); }} onKeyDown={e => {
    onKeyDown?.(e);
    if (e.key !== 'Escape' || !onDismiss) return;
    e.stopPropagation();
    if (e.defaultPrevented) return;
    e.preventDefault();
    onDismiss();
  }}>{children}</FocusTrap>;
}
