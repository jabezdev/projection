import { Col, Lines, Muted, Row, Tag, tallyClass } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { reference, slides, translation } from '../slide-cards-r1-bible/verses';

export const title = 'Picked: verse gutter';
export const idea = 'Round 1 pick: verse gutter (4a, 4b for split verses) with two translations side by side, no screens view yet.';

export default function Variant() {
  const live = useLive(0);
  return <Frame>
    <Title right={<Row gap={4}><Tag>{translation}</Tag><Tag>+ ABTAG</Tag></Row>}>† {reference}</Title>
    <Row gap={0} style={{ padding: '2px 8px', borderBottom: '1px solid var(--ink)' }}><span style={{ width: 40 }}/><Muted>{translation}</Muted><span className="wf-grow"/><Muted>ABTAG</Muted><span style={{ width: 200 }}/></Row>
    {slides.map((s, i) => <button key={i} className={`wf-list-item${tallyClass(live.tally(i))}`} style={{ marginTop: 0, borderWidth: '0 0 1px 0', alignItems: 'flex-start' }} onClick={() => live.cue(i)}>
      <b style={{ width: 32, flexShrink: 0 }}>{s.v}</b>
      <span className="wf-grow">{s.text}</span>
      <Col w={240} style={{ paddingLeft: 8, borderLeft: '1px dashed var(--ink)' }}><Lines n={2}/></Col>
    </button>)}
  </Frame>;
}
