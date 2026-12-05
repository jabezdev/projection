import { Btn, Col, Img, Muted, Row } from '../../kit';
import { AirTag, Frame, Pair, Title } from '../_slide-cards/frame';

export const title = 'Start from a marker';
export const idea = 'Bold: a video can carry markers set in the item editor (Start, Story, Interview, Ending). They show as keys under the thumbnail; click one to play from that point, for example to skip a long intro live.';

export default function Variant() {
  return <Frame><Pair render={(live, flip) => <>
    <Title right={<AirTag live={live}/>}>Testimony: Maria</Title>
    <Row gap={12} style={{ padding: '10px 12px' }}>
      <Img w={260} label="▶ 4:20" tally={live && 'air'} onClick={flip}/>
      <Col gap={4} grow>
        <Muted>Play from</Muted>
        {[['0:00', 'Start'], ['0:35', 'Story'], ['2:10', 'Interview'], ['3:50', 'Ending']].map(([t, name], i) =>
          <Btn key={t} wide on={live && i === 1} onClick={flip}><span style={{ width: 40 }}>{t}</span><span className="wf-grow">{name}</span></Btn>)}
      </Col>
    </Row>
  </>}/></Frame>;
}
