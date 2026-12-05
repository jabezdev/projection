import { useState } from 'react';
import { Btn, Grid, Img, Muted, Row } from '../../kit';
import { Frame, Title } from '../_slide-cards/frame';
import { initialSources } from './sources';

export const title = 'Picked: source switcher';
export const idea = 'Round 1 pick: multi-source switcher grid with Take off and + Source, without v1’s signal details and Fit / Fill / screen config.';

export default function Variant() {
  const [at, setAt] = useState<number | null>(1);
  return <Frame>
    <Title right={<Muted>{initialSources.length} sources</Muted>}>▣ Inputs</Title>
    <Grid cols={4} gap={6} style={{ padding: '10px 12px' }}>
      {initialSources.map((s, i) => <Btn key={s.id} wide on={at === i} onClick={() => setAt(i)}>
        <span style={{ display: 'flex', flexDirection: 'column', gap: 4, width: '100%' }}><Img label={s.signal ? undefined : '⚠ no signal'}/>{s.name}</span>
      </Btn>)}
    </Grid>
    <Row gap={4} style={{ padding: '0 12px 10px' }}><Btn small onClick={() => setAt(null)}>Take off</Btn><Btn small>+ Source</Btn></Row>
  </Frame>;
}
