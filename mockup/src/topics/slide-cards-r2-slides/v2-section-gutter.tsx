import { useState } from 'react';
import { Btn, Col, Grid, Img, Muted, Row, Segmented } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { deckTitle } from '../slide-cards-r1-slides/deck';
import { initialSections, rangeOf } from './sections';

export const title = 'Slide sections in a left gutter';
export const idea = 'Matches the song part gutter: each slide section (Intro, Point 1, Point 2…) sits in a sticky left gutter beside its resizable S / M / L grid of slides.';

export default function Variant() {
  const live = useLive(3);
  const [size, setSize] = useState('M');
  const cols = { S: 6, M: 4, L: 3 }[size] ?? 4;
  return <Frame>
    <Title right={<Row center gap={4}><Segmented options={['S', 'M', 'L']} value={size} onChange={setSize}/><Btn small>+ Section</Btn></Row>}>{deckTitle}</Title>
    {initialSections.map((sec, si) => <Row key={sec.id} gap={0} style={{ borderTop: si > 0 ? '1.5px solid var(--ink)' : undefined }}>
      <div style={{ width: 96, flexShrink: 0, borderRight: '3px solid var(--ink)' }}>
        <Col gap={2} style={{ position: 'sticky', top: 0, padding: '8px 8px' }}>
          <b style={{ fontSize: 12 }}>{sec.name}</b>
          <Muted>{sec.start + 1}–{sec.end}</Muted>
        </Col>
      </div>
      <Grid cols={cols} gap={6} style={{ padding: '8px 10px', flex: 1 }}>
        {rangeOf(sec).map(i => <Img key={i} label={i + 1} tally={live.tally(i)} onClick={() => live.cue(i)}/>)}
      </Grid>
    </Row>)}
  </Frame>;
}
