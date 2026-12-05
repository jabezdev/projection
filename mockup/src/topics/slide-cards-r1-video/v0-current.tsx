import { Img, Row, Tag } from '../../kit';
import { AirTag, Frame, Pair, Title } from '../_slide-cards/frame';

export const title = 'Current video';
export const idea = 'Today: title bar, a 320 px thumbnail with a play symbol on hover, and its options as chips beside it. Play state lives only in the Now playing bar at the bottom of the column.';

export default function Variant() {
  return <Frame><Pair render={(live, flip) => <>
    <Title>Countdown 10s</Title>
    <Row center gap={16} style={{ padding: '12px 16px' }}>
      <div style={{ width: 300, position: 'relative' }}><Img label={live ? undefined : '▶'} tally={live && 'air'} onClick={flip}/><div style={{ position: 'absolute', top: 6, left: 6 }}><AirTag live={live}/></div></div>
      <Row wrap gap={4}><Tag>On confidence</Tag><Tag>To 0:10</Tag></Row>
    </Row>
  </>}/></Frame>;
}
