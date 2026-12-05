import { Btn, Col, Img, Muted, Note, Row } from '../../kit';
import { AirTag, Frame, Pair, Title } from '../_slide-cards/frame';

export const title = 'Show or background';
export const idea = 'Bold: two ways to use an image. “Show” puts it up on its own, like today. “As background” puts it behind the text and keeps it there under the next songs until another background replaces it.';

export default function Variant() {
  return <Frame><Pair render={(live, flip) => <>
    <Title right={<AirTag live={live}/>}>Welcome</Title>
    <Row gap={12} style={{ padding: '10px 12px' }}>
      <Img w={220} tally={live && 'air'} onClick={flip}/>
      <Col gap={6} grow>
        <Btn big on={live} onClick={flip}>Show</Btn>
        <Btn>As background</Btn>
        <Muted>Click the picture = Show</Muted>
        <Note>New behaviour: an image as a lasting background layer.</Note>
      </Col>
    </Row>
  </>}/></Frame>;
}
