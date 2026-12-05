import { useState } from 'react';
import { Btn, Col, Grid, Img, Muted, Row, Segmented, Toggle } from '../../kit';
import { AirTag, Frame, Title } from '../_slide-cards/frame';
import { initialSources, type Source } from './sources';

export const title = 'Switcher left, live config right';
export const idea = 'A 2×2 source switcher on the left paired with the selected source’s config panel on the right, so you can inspect and configure an off-air source before taking it live.';

export default function Variant() {
  const [sources, setSources] = useState<Source[]>(initialSources);
  const [live, setLive] = useState<number | null>(1);
  const [sel, setSel] = useState(1);
  const cur = sources[sel];
  const patch = (p: Partial<Source>) => setSources(list => list.map((s, i) => i === sel ? { ...s, ...p } : s));
  return <Frame>
    <Title right={<Row center gap={6}><AirTag live={live !== null}/><Btn small onClick={() => setLive(null)} disabled={live === null}>Take off</Btn><Btn small>+ Source</Btn></Row>}>▣ Inputs</Title>
    <Row gap={0}>
      <Grid cols={2} gap={6} style={{ padding: 10, flex: 1 }}>
        {sources.map((s, i) => <Btn key={s.id} wide on={live === i} onClick={() => setSel(i)}>
          <span style={{ display: 'flex', flexDirection: 'column', gap: 3, width: '100%' }}>
            <Img label={s.signal ? 'live picture' : '⚠ no signal'}/>
            <span>{sel === i ? `▸ ${s.name}` : s.name}</span>
          </span>
        </Btn>)}
      </Grid>
      <Col gap={8} w={250} style={{ padding: 10, borderLeft: '1px solid var(--ink)' }}>
        <Row center gap={6}><b className="wf-grow">{cur.name}</b>{live === sel ? <AirTag live/> : <Btn small onClick={() => setLive(sel)}>Take live</Btn>}</Row>
        <Muted>{cur.signal ? '● Signal' : '⚠ No signal'}, {cur.detail}</Muted>
        <Row center gap={6}><Muted>Picture</Muted><Segmented options={['Fit', 'Fill']} value={cur.fit} onChange={fit => patch({ fit })}/></Row>
        <Toggle label="Projection" on={cur.proj} onChange={proj => patch({ proj })}/>
        <Toggle label="Confidence" on={cur.conf} onChange={conf => patch({ conf })}/>
      </Col>
    </Row>
  </Frame>;
}
