import type { MouseEvent, ReactNode } from 'react';
import { stepClass, type Marks } from './types';

type LineProps = { step: number; code: ReactNode; marks: Marks; onCue: (step: number) => void; onFix?: () => void; children: ReactNode };
const fixProps = (onFix?: () => void) => onFix ? { title: 'Right-click to fix a typo in this slide', onContextMenu: (e: MouseEvent) => { e.preventDefault(); onFix(); } } : {};

export function LyricLine({ step, code, marks, onCue, onFix, children }: LineProps) {
  return <button {...fixProps(onFix)} aria-current={marks.live === step ? 'step' : undefined} data-step-index={step} className={`lyric-line ${stepClass(marks, step)}`} onClick={() => onCue(step)}>
    <span className="line-code">{code}</span><span className="line-text">{children}</span>
  </button>;
}

export function ScreenTile({ step, code, caption, marks, onCue, onFix, children }: LineProps & { caption?: string }) {
  return <button {...fixProps(onFix)} data-step-index={step} className={`screen-tile ${stepClass(marks, step)}`} onClick={() => onCue(step)}>
    <span className="screen-code">{code}</span>
    <span className="screen-text">{children}</span>
    {caption && <span className="screen-caption">{caption}</span>}
  </button>;
}
