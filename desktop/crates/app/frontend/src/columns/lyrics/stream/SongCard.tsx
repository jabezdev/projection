import { useMemo, useState, type CSSProperties } from 'react';
import { occurrences, sectionCode, sectionColor, sectionLabel } from '../../../song/song';
import CueButtons from '../CueButtons';
import ItemBar from './ItemBar';
import { LyricLine, ScreenTile } from './Lines';
import QuickEdit, { type Fix } from './QuickEdit';
import type { CardProps } from './types';

export default function SongCard({ item, marks, grid, onCue, onAir, onError, onEdit }: CardProps) {
  const [fix, setFix] = useState<Fix | null>(null);
  const parts = useMemo(() => occurrences(item), [item]);
  const cues = item.song?.cues ?? [];
  const onItem = onAir?.itemId === item.id ? onAir : null;
  const at = (step: number) => cues.filter(c => c.steps.includes(step));
  const lane = cues.some(c => c.steps.length > 0);
  const cue = (step: number) => onCue(step);
  const fixer = (at: number, slide: number, text: string) => item.song ? () => setFix({ at, slide, text }) : undefined;
  return <>
    <ItemBar item={item} marks={marks}><CueButtons itemId={item.id} cues={cues.filter(c => !c.steps.length)} onAir={onItem} loose onError={onError}/></ItemBar>
    {parts.map(({ key, section, lines, start }, part) => <div key={key} className="part-row" style={{ '--part-color': sectionColor(section) } as CSSProperties}>
      <div className="part-gutter" title={sectionLabel(section)}><b>{sectionCode(section)}</b></div>
      {grid
        ? <div className="screen-grid">{lines.map((line, i) => <div key={i} className="screen-cell">
          <ScreenTile step={start + i} code={start + i + 1} marks={marks} onCue={cue} onFix={fixer(part, i, line)}>{line}</ScreenTile>
          <CueButtons itemId={item.id} cues={at(start + i)} onAir={onItem} onError={onError}/>
        </div>)}</div>
        : <div className="part-lines">{lines.map((line, i) => <div key={i} className={`line-row ${lane ? 'has-lane' : ''}`}>
          <LyricLine step={start + i} code={start + i + 1} marks={marks} onCue={cue} onFix={fixer(part, i, line)}>{line}</LyricLine>
          {lane && <div className="cue-lane"><CueButtons itemId={item.id} cues={at(start + i)} onAir={onItem} onError={onError}/></div>}
        </div>)}</div>}
    </div>)}
    {fix && <QuickEdit item={item} fix={fix} onEdit={onEdit} onError={onError} onClose={() => setFix(null)}/>}
  </>;
}
