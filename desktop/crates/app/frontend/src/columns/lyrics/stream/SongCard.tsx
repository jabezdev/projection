import { useMemo, type CSSProperties } from 'react';
import { playMusic } from '../../../api/playback';
import { occurrences, sectionCode, sectionColor, sectionLabel } from '../../../song/song';
import CueButtons from '../CueButtons';
import ItemBar from './ItemBar';
import KeyShift from './KeyShift';
import { LyricLine, ScreenTile } from './Lines';
import type { CardProps } from './types';

export default function SongCard({ item, marks, grid, onCue, onAir, onError, onEdit }: CardProps) {
  const parts = useMemo(() => occurrences(item), [item]);
  const cues = item.song?.cues ?? [];
  const audio = item.song?.audio;
  const onItem = onAir?.itemId === item.id ? onAir : null;
  const at = (step: number) => cues.filter(c => c.steps.includes(step));
  const lane = cues.some(c => c.steps.length > 0);
  const cue = (step: number) => onCue(step);
  return <>
    <ItemBar item={item} marks={marks}>
      <KeyShift item={item} onEdit={onEdit}/>
      {audio?.path && <button className="cue-button" title="Play this song's backing track on the music layer" onClick={() => void playMusic({ type: 'file', path: audio.path }).catch(e => onError(String(e)))}>Play track</button>}
      <CueButtons itemId={item.id} cues={cues.filter(c => !c.steps.length)} onAir={onItem} loose onError={onError}/>
    </ItemBar>
    {parts.map(({ key, section, lines, start, codeOverride }) => <div key={key} className="part-row" style={{ '--part-color': sectionColor(section) } as CSSProperties}>
      <div className="part-gutter" title={section.notes ? `${sectionLabel(section)}: ${section.notes}` : sectionLabel(section)}><b>{codeOverride ?? sectionCode(section)}</b></div>
      {grid
        ? <div className="screen-grid">{lines.map((line, i) => <div key={i} className="screen-cell">
          <ScreenTile step={start + i} code={start + i + 1} marks={marks} onCue={cue}>{line}</ScreenTile>
          <CueButtons itemId={item.id} cues={at(start + i)} onAir={onItem} onError={onError}/>
        </div>)}</div>
        : <div className="part-lines">{lines.map((line, i) => {
          const note = section.slideNotes?.[i]?.trim() || (i === 0 ? section.notes?.trim() : '');
          return <div key={i} className={`line-row ${lane ? 'has-lane' : ''}`}>
            <LyricLine step={start + i} code={start + i + 1} marks={marks} onCue={cue}>{line}{note && <span className="slide-note">{note}</span>}</LyricLine>
            {lane && <div className="cue-lane"><CueButtons itemId={item.id} cues={at(start + i)} onAir={onItem} onError={onError}/></div>}
          </div>;
        })}</div>}
    </div>)}
  </>;
}
