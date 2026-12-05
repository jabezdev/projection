import { Btn, Col, Muted, Row } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { reference, slides } from './verses';

export const title = 'Verse keys and read-on';
export const idea = 'Compact: a row of verse keys like song part keys, the verse on air in large type with the next one under it, and “+ v7” keys that add the following verses to this item live when the preacher keeps reading.';

export default function Variant() {
  const live = useLive(1);
  const at = live.at ?? 0;
  return <Frame>
    <Title>{reference}</Title>
    <Row wrap gap={3} style={{ padding: '8px 12px' }}>
      {slides.map((s, i) => <Btn key={i} small tally={live.tally(i)} onClick={() => live.cue(i)}>{s.v}</Btn>)}
      <span style={{ width: 10 }}/><Btn small title="Add Psalm 23:7 to this item">+ v7</Btn><Btn small>+ more…</Btn>
    </Row>
    <Col gap={6} style={{ padding: '4px 12px 12px' }}>
      <Muted>On air, verse {slides[at].v}</Muted>
      <div className="is-air" style={{ padding: 10, fontSize: 18 }}>{slides[at].text}</div>
      {slides[at + 1] && <><Muted>Next, verse {slides[at + 1].v}</Muted><div style={{ padding: 8, border: '2px dashed var(--ink)' }}>{slides[at + 1].text}</div></>}
    </Col>
  </Frame>;
}
