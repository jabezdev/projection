import { useState } from 'react';
import { Btn, Grid, Img, Muted, Row } from '../../kit';
import { Frame, Title } from '../_slide-cards/frame';

export const title = 'Source switcher';
export const idea = 'Bold: one capture item holds several sources, drawn as live pictures with keys under them like a video switcher. Click a source to take it live; the item stays one entry in the schedule.';

const sources = ['Laptop HDMI', 'Zoom call', 'Camera 1', 'Browser'];

export default function Variant() {
  const [at, setAt] = useState<number | null>(1);
  return <Frame>
    <Title right={<Muted>4 sources</Muted>}>▣ Inputs</Title>
    <Grid cols={4} gap={6} style={{ padding: '10px 12px' }}>
      {sources.map((s, i) => <Btn key={s} wide on={at === i} onClick={() => setAt(i)}>
        <span style={{ display: 'flex', flexDirection: 'column', gap: 4, width: '100%' }}><Img label={i === 0 ? '⚠ no signal' : undefined}/>{s}</span>
      </Btn>)}
    </Grid>
    <Row gap={4} style={{ padding: '0 12px 10px' }}><Btn small onClick={() => setAt(null)}>Take off</Btn><Btn small>+ Source</Btn></Row>
  </Frame>;
}
