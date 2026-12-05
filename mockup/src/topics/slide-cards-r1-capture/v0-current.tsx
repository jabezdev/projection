import { Col, Img, Muted, Row, Tag } from '../../kit';
import { AirTag, Frame, Pair, Title } from '../_slide-cards/frame';

export const title = 'Current capture';
export const idea = 'Today: a tile with a capture icon and the source name (no live picture), a sentence saying where it will show, and chips for Window or Screen and fit. A capture problem shows as red text.';

export default function Variant() {
  return <Frame><Pair render={(live, flip) => <>
    <Title>Zoom call</Title>
    <Row center gap={16} style={{ padding: '12px 16px' }}>
      <div style={{ width: 280, position: 'relative' }}><Img label="▣ Zoom Meeting" tally={live && 'air'} onClick={flip}/><div style={{ position: 'absolute', top: 6, left: 6 }}><AirTag live={live}/></div></div>
      <Col gap={6}><Muted>{live ? 'Live on Projection' : 'Click to show it live on Projection'}</Muted><Row gap={4}><Tag>Window</Tag><Tag>Fits the projection</Tag></Row></Col>
    </Row>
  </>}/></Frame>;
}
