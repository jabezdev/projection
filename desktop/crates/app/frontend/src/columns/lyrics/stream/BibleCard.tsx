import { useState } from 'react';
import { verseCode } from '../../../song/song';
import { Icon } from '../../../ui/Icons';
import ItemBar from './ItemBar';
import { ScreenTile } from './Lines';
import Switch from './Switch';
import { stepClass, type CardProps } from './types';

const VIEWS = ['Verses', 'Screens'] as const;

function codes(captions: string[]) {
  const seen = new Map<string, number>();
  return captions.map((caption, i) => {
    const verse = verseCode(caption)?.split(':').pop() ?? String(i + 1);
    const split = captions.filter(c => verseCode(c) === verseCode(caption)).length > 1;
    const n = seen.get(verse) ?? 0;
    seen.set(verse, n + 1);
    return split ? `${verse}${String.fromCharCode(97 + n)}` : verse;
  });
}

export default function BibleCard({ item, marks, grid, onCue, onStepBible }: CardProps) {
  const [view, setView] = useState<(typeof VIEWS)[number] | null>(null);
  const shown = view ?? (grid ? 'Screens' : 'Verses');
  if (item.kind.kind !== 'text') return null;
  const { steps, parallel = [], captions = [] } = item.kind.data;
  const verse = codes(captions);
  const twin = parallel.some(Boolean);
  const cue = (step: number) => onCue(step);
  return <>
    <ItemBar item={item} marks={marks}>
      {onStepBible && <>
        <button type="button" className="bar-button" title="Previous verse (Ctrl+Left)" onClick={() => onStepBible('prev_verse')}><Icon name="left"/>Prev</button>
        <button type="button" className="bar-button" title="Append next verse (Ctrl+Shift+Right)" onClick={() => onStepBible('append_next')}>+ Verse</button>
        <button type="button" className="bar-button" title="Next verse (Ctrl+Right)" onClick={() => onStepBible('next_verse')}>Next<Icon name="right"/></button>
      </>}
      <Switch label="Bible view" options={VIEWS} value={shown} onChange={setView}/>
    </ItemBar>
    {shown === 'Verses'
      ? <div className="part-lines">{steps.map((text, i) => <button key={i} data-step-index={i} aria-current={marks.live === i ? 'step' : undefined}
        className={`lyric-line verse-line ${twin ? 'is-twin' : ''} ${stepClass(marks, i)}`} onClick={() => cue(i)}>
        <span className="line-code">{verse[i]}</span>
        <span className="line-text">{text}</span>
        {twin && <span className="line-text is-parallel">{parallel[i]}</span>}
      </button>)}</div>
      : <div className="screen-grid is-pad">{steps.map((text, i) => <ScreenTile key={i} step={i} code={verse[i]} caption={captions[i]} marks={marks} onCue={cue}>{text}</ScreenTile>)}</div>}
  </>;
}
