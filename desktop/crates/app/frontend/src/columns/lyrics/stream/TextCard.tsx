import { useState } from 'react';
import ItemBar from './ItemBar';
import { LyricLine, ScreenTile } from './Lines';
import Switch from './Switch';
import type { CardProps } from './types';
import { t, N_ } from '../../../i18n';

const VIEWS = [N_("Lines"), N_("Screens")] as const;

export default function TextCard({ item, marks, grid, onCue }: CardProps) {
  const [view, setView] = useState<(typeof VIEWS)[number] | null>(null);
  const shown = view ?? (grid ? N_("Screens") : N_("Lines"));
  const steps = item.kind.kind === 'text' ? item.kind.data.steps : [];
  const cue = (step: number) => onCue(step);
  return <>
    <ItemBar item={item} marks={marks}><Switch label={t("Text view")} options={VIEWS} value={shown} onChange={setView}/></ItemBar>
    {shown === 'Lines'
      ? <div className="part-lines">{steps.map((text, i) => <LyricLine key={i} step={i} code={i + 1} marks={marks} onCue={cue}>{text}</LyricLine>)}</div>
      : <div className="screen-grid is-pad">{steps.map((text, i) => <ScreenTile key={i} step={i} code={i + 1} marks={marks} onCue={cue}>{text}</ScreenTile>)}</div>}
  </>;
}
