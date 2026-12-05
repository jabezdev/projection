import { useState } from 'react';
import { Grid, Segmented, tallyClass } from '../../kit';
import { Frame, LineBtn, Title, useLive } from '../_slide-cards/frame';
import { item, slides } from '../slide-cards-r1-text/text';

export const title = 'Lines or screens toggle';
export const idea = 'Starts as numbered line-by-line rows. A Lines / Screens switch in the title bar flips the card to 16:9 projected screens (3 across).';

export default function Variant() {
  const live = useLive(1);
  const [view, setView] = useState('Lines');
  return <Frame>
    <Title right={<Segmented options={['Lines', 'Screens']} value={view} onChange={setView}/>}>{item.title}</Title>
    {view === 'Lines'
      ? slides.map((text, i) => <LineBtn key={i} code={i + 1} tally={live.tally(i)} onClick={() => live.cue(i)}>{text}</LineBtn>)
      : <Grid cols={3} gap={6} style={{ padding: 8 }}>
        {slides.map((text, i) => <button key={i} className={`wf-btn${tallyClass(live.tally(i))}`} onClick={() => live.cue(i)}
          style={{ aspectRatio: '16 / 9', flexDirection: 'column', whiteSpace: 'pre-line', position: 'relative', fontSize: 12 }}>
          <span style={{ position: 'absolute', top: 2, left: 4, fontSize: 10 }}>{i + 1}</span>{text}
        </button>)}
      </Grid>}
  </Frame>;
}
