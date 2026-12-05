import type { ReactNode } from 'react';
import { stepClass, type Marks } from './types';

type LineProps = { step: number; code: ReactNode; marks: Marks; onCue: (step: number) => void; children: ReactNode };

export function LyricLine({ step, code, marks, onCue, children }: LineProps) {
  return <button aria-current={marks.live === step ? 'step' : undefined} data-step-index={step} className={`lyric-line ${stepClass(marks, step)}`} onClick={() => onCue(step)}>
    <span className="line-code">{code}</span><span className="line-text">{children}</span>
  </button>;
}

export function ScreenTile({ step, code, caption, marks, onCue, children }: LineProps & { caption?: string }) {
  return <button data-step-index={step} className={`screen-tile ${stepClass(marks, step)}`} onClick={() => onCue(step)}>
    <span className="screen-code">{code}</span>
    <span className="screen-text">{children}</span>
    {caption && <span className="screen-caption">{caption}</span>}
  </button>;
}
