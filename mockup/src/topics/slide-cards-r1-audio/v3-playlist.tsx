import { useState } from 'react';
import { Btn, Col, Muted, Row, Select, tallyClass } from '../../kit';
import { Frame, Title } from '../_slide-cards/frame';

export const title = 'Playlist';
export const idea = 'Bold: one audio item can hold several tracks. The card lists them, the playing one is marked, and they run in order with a crossfade. Click a track to jump to it. Good for offering or pre-service music.';

const tracks = [['Offering music', '3:42'], ['Quiet piano', '4:10'], ['Strings pad', '6:00'], ['Ambient bed', '8:30']];

export default function Variant() {
  const [at, setAt] = useState<number | null>(1);
  return <Frame>
    <Title right={<Row center gap={4}><Muted>crossfade</Muted><Select options={['2 s', '4 s', '8 s']} value="4 s"/><Btn small on>Loop list</Btn></Row>}>♪ Offering playlist</Title>
    <Col gap={0}>
      {tracks.map(([name, len], i) => <button key={name} className={`wf-list-item${tallyClass(at === i ? 'air' : at !== null && at + 1 === i && 'next')}`}
        style={{ marginTop: 0, borderWidth: '0 0 1px 0' }} onClick={() => setAt(i)}>
        <b style={{ width: 20 }}>{at === i ? '▶' : i + 1}</b><span className="wf-grow">{name}</span><Muted>{at === i ? `1:12 / ${len}` : len}</Muted>
      </button>)}
    </Col>
    <Row gap={4} style={{ padding: 8 }}><Btn small onClick={() => setAt(null)}>■ Stop</Btn><Btn small>Fade out</Btn><Btn small>+ Track</Btn></Row>
  </Frame>;
}
