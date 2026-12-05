import { Btn, Col, Img, Muted, Row, Slider, Tag } from '../../kit';
import { AirTag, Frame, Pair, Title } from '../_slide-cards/frame';

export const title = 'Transport in the card';
export const idea = 'While the video plays, its own card grows a transport (stop, pause, position, time left) right under the picture, so you never look away to the bottom bar. Waiting, it is just thumbnail, length and options.';

export default function Variant() {
  return <Frame><Pair render={(live, flip) => <>
    <Title right={<AirTag live={live}/>}>Countdown 10s</Title>
    <Row gap={12} style={{ padding: '10px 12px' }}>
      <Col gap={4} w={280}>
        <Img label={live ? undefined : '▶ 0:10'} tally={live && 'air'} onClick={flip}/>
        {live && <Row center gap={4}><Btn small>■</Btn><Btn small on>❚❚</Btn><span>0:04</span><Slider grow value={40}/><b>−0:06</b></Row>}
      </Col>
      <Col gap={4}><Row wrap gap={4}><Tag>On confidence</Tag><Tag>Plays once</Tag></Row>{!live && <Muted>Click the picture to play</Muted>}</Col>
    </Row>
  </>}/></Frame>;
}
