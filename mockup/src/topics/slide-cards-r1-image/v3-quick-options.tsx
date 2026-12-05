import { useState } from 'react';
import { Col, Img, Muted, Row, Segmented, Select, Toggle } from '../../kit';
import { AirTag, Frame, Pair, Title } from '../_slide-cards/frame';

export const title = 'Thumbnail and options';
export const idea = 'A mid-size thumbnail with the options you change during a service right beside it: fit or fill, show on confidence, and hold for a time then go to the next item. Changes apply at once.';

function Options() {
  const [fit, setFit] = useState('Fit');
  const [conf, setConf] = useState(false);
  return <Col gap={6}>
    <Row center gap={6}><Muted>Fill</Muted><Segmented options={['Fit', 'Fill', 'Stretch']} value={fit} onChange={setFit}/></Row>
    <Toggle label="Also on confidence" on={conf} onChange={setConf}/>
    <Row center gap={6}><Muted>Then</Muted><Select options={['Stay up', 'Next item after 10 s', 'Next item after 30 s']}/></Row>
  </Col>;
}

export default function Variant() {
  return <Frame><Pair render={(live, flip) => <>
    <Title right={<AirTag live={live}/>}>Welcome</Title>
    <Row gap={14} style={{ padding: '10px 12px' }}><Img w={240} tally={live && 'air'} onClick={flip}/><Options/></Row>
  </>}/></Frame>;
}
