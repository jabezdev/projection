import { Img, Row, Tag } from '../../kit';
import { Frame, Pair, Title } from '../_slide-cards/frame';

export const title = 'Current audio';
export const idea = 'Today: built like a video card, a big audio thumbnail with options as chips. Click plays it as music, and the tile lights as on air while the music plays.';

export default function Variant() {
  return <Frame><Pair render={(live, flip) => <>
    <Title>Offering music</Title>
    <Row center gap={16} style={{ padding: '12px 16px' }}>
      <div style={{ width: 300 }}><Img label={live ? '♪ playing' : '♪'} tally={live && 'air'} onClick={flip}/></div>
      <Row wrap gap={4}><Tag>Loops</Tag><Tag>Volume 80%</Tag></Row>
    </Row>
  </>}/></Frame>;
}
