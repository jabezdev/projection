import { useState } from 'react';
import { Btn, Col, Grid, Img, Muted, Row, Segmented, Toggle } from '../../kit';
import { AirTag, Frame, Title } from '../_slide-cards/frame';
import { initialSources, type Source } from './sources';

export const title = 'Switcher with config strip below';
export const idea = 'Source switcher grid on top (live thumbnails with signal status); directly below sits the active source’s signal lamp, resolution, Fit / Fill and Projection / Confidence settings.';

export default function Variant() {
  const [sources, setSources] = useState<Source[]>(initialSources);
  const [live, setLive] = useState<number | null>(1);
  const [sel, setSel] = useState(1);
  const cur = sources[sel];
  const patch = (p: Partial<Source>) => setSources(list => list.map((s, i) => i === sel ? { ...s, ...p } : s));
  return <Frame>
    <Title right={<Row center gap={6}><AirTag live={live !== null}/><Btn small onClick={() => setLive(null)} disabled={live === null}>Take off</Btn><Btn small>+ Source</Btn></Row>}>▣ Inputs</Title>
    <Grid cols={4} gap={6} style={{ padding: '10px 12px' }}>
      {sources.map((s, i) => <Btn key={s.id} wide on={live === i} onClick={() => { setLive(i); setSel(i); }}>
        <span style={{ display: 'flex', flexDirection: 'column', gap: 4, width: '100%' }}>
          <Img label={s.signal ? 'live picture' : '⚠ no signal'}/>
          <span>{s.name}</span>
        </span>
      </Btn>)}
    </Grid>
    <Col gap={6} style={{ padding: '8px 12px', borderTop: '1px dashed var(--ink)' }}>
      <Row center gap={8}>
        <b>{cur.name}</b>
        <Muted>{cur.signal ? '● Signal' : '⚠ No signal'}, {cur.detail}</Muted>
      </Row>
      <Row center wrap gap={12}>
        <Row center gap={6}><Muted>Picture</Muted><Segmented options={['Fit', 'Fill']} value={cur.fit} onChange={fit => patch({ fit })}/></Row>
        <Toggle label="Projection" on={cur.proj} onChange={proj => patch({ proj })}/>
        <Toggle label="Confidence" on={cur.conf} onChange={conf => patch({ conf })}/>
      </Row>
    </Col>
  </Frame>;
}
