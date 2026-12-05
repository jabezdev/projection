import { useState } from 'react';
import { Col, Img, Muted, Row, Segmented, Tag } from '../../kit';
import { AirTag, Frame, Pair, Title } from '../_slide-cards/frame';

export const title = 'Live picture and signal';
export const idea = 'The thumbnail is the live picture, updating a few times a second, with a signal lamp and resolution under it (● Signal, 1920×1080). Fit or fill and which screens sit beside it.';

function Options() {
  const [fit, setFit] = useState('Fit');
  return <Col gap={6}>
    <Row center gap={6}><Muted>Picture</Muted><Segmented options={['Fit', 'Fill']} value={fit} onChange={setFit}/></Row>
    <Row gap={4}><Tag>Projection</Tag><Tag>Confidence</Tag></Row>
  </Col>;
}

export default function Variant() {
  return <Frame><Pair render={(live, flip) => <>
    <Title right={<AirTag live={live}/>}>Zoom call</Title>
    <Row gap={12} style={{ padding: '10px 12px' }}>
      <Col gap={3} w={260}><Img label="live picture" tally={live && 'air'} onClick={flip}/><Muted>● Signal, Zoom Meeting window, 1920×1080, 30 fps</Muted></Col>
      <Options/>
    </Row>
  </>}/></Frame>;
}
