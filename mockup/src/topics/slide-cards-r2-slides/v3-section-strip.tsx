import { useState } from 'react';
import { Btn, Col, Grid, Img, Muted, Row, Segmented } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { deck, deckTitle } from '../slide-cards-r1-slides/deck';
import { initialSections, rangeOf } from './sections';

export const title = 'Section jump strip + resizable grid';
export const idea = 'A section strip under the title lets you filter to one section or show All, while keeping inline section headers and S / M / L grid sizing.';

export default function Variant() {
  const live = useLive(3);
  const [size, setSize] = useState('M');
  const [pick, setPick] = useState<string>('all');
  const cols = { S: 6, M: 4, L: 3 }[size] ?? 4;
  const shown = pick === 'all' ? initialSections : initialSections.filter(s => s.id === pick);
  return <Frame>
    <Title right={<Row center gap={4}><Segmented options={['S', 'M', 'L']} value={size} onChange={setSize}/><Btn small>+ Section</Btn></Row>}>{deckTitle}</Title>
    <Row wrap gap={4} style={{ padding: '6px 12px', borderBottom: '1px solid var(--ink)' }}>
      <Btn small on={pick === 'all'} onClick={() => setPick('all')}>All ({deck.length})</Btn>
      {initialSections.map(s => <Btn key={s.id} small on={pick === s.id} onClick={() => setPick(s.id)}>{s.name} ({s.end - s.start})</Btn>)}
    </Row>
    {shown.map((sec, si) => <Col key={sec.id} gap={0} style={{ borderTop: si > 0 ? '1.5px solid var(--ink)' : undefined }}>
      <Row center gap={6} style={{ padding: '6px 12px 0' }}><b>{sec.name}</b><Muted>slides {sec.start + 1}–{sec.end}</Muted></Row>
      <Grid cols={cols} gap={6} style={{ padding: '6px 12px 10px' }}>
        {rangeOf(sec).map(i => <Img key={i} label={i + 1} tally={live.tally(i)} onClick={() => live.cue(i)}/>)}
      </Grid>
    </Col>)}
  </Frame>;
}
