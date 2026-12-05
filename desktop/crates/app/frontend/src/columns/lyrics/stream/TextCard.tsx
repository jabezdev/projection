import { useState } from 'react';
import ItemBar from './ItemBar';
import { LyricLine, ScreenTile } from './Lines';
import Switch from './Switch';
import type { CardProps } from './types';

const VIEWS = ['Lines', 'Screens'] as const;

export default function TextCard({ item, marks, grid, onCue }: CardProps) {
  const [view, setView] = useState<(typeof VIEWS)[number] | null>(null);
  const shown = view ?? (grid ? 'Screens' : 'Lines');
  const steps = item.kind.kind === 'text' ? item.kind.data.steps : [];
  const cue = (step: number) => onCue(step);
  return <>
    <ItemBar item={item} marks={marks}><Switch label="Text view" options={VIEWS} value={shown} onChange={setView}/></ItemBar>
    {shown === 'Lines'
      ? <div className="part-lines">{steps.map((text, i) => <LyricLine key={i} step={i} code={i + 1} marks={marks} onCue={cue}>{text}</LyricLine>)}</div>
      : <div className="screen-grid is-pad">{steps.map((text, i) => <ScreenTile key={i} step={i} code={i + 1} marks={marks} onCue={cue}>{text}</ScreenTile>)}</div>}
  </>;
}
