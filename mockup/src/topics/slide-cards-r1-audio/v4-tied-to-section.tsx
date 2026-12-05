import { useState } from 'react';
import { Btn, Col, Muted, Row, Slider, Toggle } from '../../kit';
import { Frame, Pair, Title } from '../_slide-cards/frame';

export const title = 'Plays under a section';
export const idea = 'Bold: audio can belong to its section. It starts on its own when the section’s first item goes up and fades out when the next section starts. The card shows that link with switches, plus a plain play button for doing it by hand.';

function Rules() {
  const [start, setStart] = useState(true);
  const [stop, setStop] = useState(true);
  return <Col gap={4}>
    <Toggle label="Start with Tithes and Offering" on={start} onChange={setStart}/>
    <Toggle label="Fade out when Message starts" on={stop} onChange={setStop}/>
  </Col>;
}

export default function Variant() {
  return <Frame before="2 Corinthians 9:6–8" after="Message (next section)"><Pair render={(live, flip) => <>
    <Title right={<Muted>under: Tithes and Offering</Muted>}>♪ Offering music</Title>
    <Row center gap={12} style={{ padding: '8px 12px' }}>
      <Btn big on={live} onClick={flip}>{live ? '❚❚' : '▶'}</Btn>
      <Col grow gap={4}><Slider value={live ? 32 : 0} label={<Muted>{live ? '1:12' : '0:00'}</Muted>}/><Rules/></Col>
    </Row>
  </>}/></Frame>;
}
