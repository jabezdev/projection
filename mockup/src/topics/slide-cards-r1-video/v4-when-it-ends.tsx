import { useState } from 'react';
import { Col, Img, Muted, Row, Segmented, Tag } from '../../kit';
import { AirTag, Frame, Pair, Title } from '../_slide-cards/frame';

export const title = 'When it ends';
export const idea = 'The card says, and lets you change, what happens when the video ends: hold the last frame, go to the next item, loop, or go to black. Next item shows its name, so the countdown flows straight into the first song.';

function Ending() {
  const [end, setEnd] = useState('Next item');
  return <Col gap={4}>
    <Muted>When it ends</Muted>
    <Segmented options={['Hold', 'Next item', 'Loop', 'Black']} value={end} onChange={setEnd}/>
    <Muted>{end === 'Next item' ? '→ Morning Light, Verse 1' : end === 'Hold' ? 'last frame stays up' : end === 'Loop' ? 'plays again until you cue something' : 'Black key turns on'}</Muted>
  </Col>;
}

export default function Variant() {
  return <Frame><Pair render={(live, flip) => <>
    <Title right={<AirTag live={live}/>}>Countdown 10s</Title>
    <Row gap={12} style={{ padding: '10px 12px' }}>
      <Img w={240} label={live ? '0:04 left' : '▶ 0:10'} tally={live && 'air'} onClick={flip}/>
      <Col gap={8}><Ending/><Row gap={4}><Tag>On confidence</Tag></Row></Col>
    </Row>
  </>}/></Frame>;
}
