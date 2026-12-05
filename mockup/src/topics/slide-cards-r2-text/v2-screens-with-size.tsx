import { useState } from 'react';
import { Grid, Row, Segmented, tallyClass } from '../../kit';
import { Frame, LineBtn, Title, useLive } from '../_slide-cards/frame';
import { item, slides } from '../slide-cards-r1-text/text';

export const title = 'Screens with size control';
export const idea = 'Same Lines / Screens toggle in the title bar, plus an S / M / L grid size control when viewing as screens so denser announcements stay easy to read.';

export default function Variant() {
  const live = useLive(1);
  const [view, setView] = useState('Screens');
  const [size, setSize] = useState('M');
  const cols = { S: 4, M: 3, L: 2 }[size] ?? 3;
  return <Frame>
    <Title right={<Row center gap={4}>
      {view === 'Screens' && <Segmented options={['S', 'M', 'L']} value={size} onChange={setSize}/>}
      <Segmented options={['Lines', 'Screens']} value={view} onChange={setView}/>
    </Row>}>{item.title}</Title>
    {view === 'Lines'
      ? slides.map((text, i) => <LineBtn key={i} code={i + 1} tally={live.tally(i)} onClick={() => live.cue(i)}>{text}</LineBtn>)
      : <Grid cols={cols} gap={6} style={{ padding: 8 }}>
        {slides.map((text, i) => <button key={i} className={`wf-btn${tallyClass(live.tally(i))}`} onClick={() => live.cue(i)}
          style={{ aspectRatio: '16 / 9', flexDirection: 'column', whiteSpace: 'pre-line', position: 'relative', fontSize: size === 'L' ? 13 : 11 }}>
          <span style={{ position: 'absolute', top: 2, left: 4, fontSize: 10 }}>{i + 1}</span>{text}
        </button>)}
      </Grid>}
  </Frame>;
}
