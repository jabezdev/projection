import { useState } from 'react';
import { Btn, Col, Grid, Img, Muted, Row, Segmented } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { deckTitle } from '../slide-cards-r1-slides/deck';
import { initialSections, rangeOf } from './sections';

export const title = 'Resizable grid with section headers';
export const idea = 'S / M / L resizes the grid (6, 4, or 3 across). Slides are grouped under collapsible section headers (Intro, Point 1, Point 2, etc.) with a + Section action in the header.';

export default function Variant() {
  const live = useLive(3);
  const [size, setSize] = useState('M');
  const [closed, setClosed] = useState<Record<string, boolean>>({});
  const cols = { S: 6, M: 4, L: 3 }[size] ?? 4;
  const flip = (id: string) => setClosed(c => ({ ...c, [id]: !c[id] }));
  return <Frame>
    <Title right={<Row center gap={4}><Segmented options={['S', 'M', 'L']} value={size} onChange={setSize}/><Btn small>+ Section</Btn></Row>}>{deckTitle}</Title>
    {initialSections.map((sec, si) => {
      const ids = rangeOf(sec);
      const isClosed = !!closed[sec.id];
      return <Col key={sec.id} gap={0} style={{ borderTop: si > 0 ? '1.5px solid var(--ink)' : undefined }}>
        <Row center gap={6} style={{ padding: '5px 12px', borderBottom: isClosed ? undefined : '1px dashed var(--ink)' }}>
          <Btn small onClick={() => flip(sec.id)}>{isClosed ? '▸' : '▾'}</Btn>
          <b>{sec.name}</b>
          <Muted>slides {sec.start + 1}–{sec.end}</Muted>
          <span className="wf-grow"/>
          <Btn small>Rename</Btn>
        </Row>
        {!isClosed && <Grid cols={cols} gap={6} style={{ padding: '8px 12px' }}>
          {ids.map(i => <Img key={i} label={i + 1} tally={live.tally(i)} onClick={() => live.cue(i)}/>)}
        </Grid>}
      </Col>;
    })}
  </Frame>;
}
