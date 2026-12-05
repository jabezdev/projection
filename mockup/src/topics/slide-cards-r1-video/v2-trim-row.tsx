import { Col, Img, Muted, Row, Tag, tallyClass } from '../../kit';
import { Frame, Pair } from '../_slide-cards/frame';

export const title = 'Row with trim bar';
export const idea = 'A compact row: small thumbnail, title, length, then a bar of the whole clip with the in and out points marked and, when it plays, a playhead. You see the trim (start 0:02, end 0:10) without opening the editor.';

function TrimBar({ live }: { live: boolean }) {
  return <div style={{ position: 'relative', height: 14, border: '1px solid var(--ink)' }}>
    <div style={{ position: 'absolute', left: '10%', right: '15%', top: 0, bottom: 0, borderLeft: '3px solid var(--ink)', borderRight: '3px solid var(--ink)', borderTop: '3px solid var(--ink)' }}/>
    {live && <div style={{ position: 'absolute', left: '42%', top: -3, bottom: -3, borderLeft: '2px solid var(--ink)' }}/>}
  </div>;
}

export default function Variant() {
  return <Frame><Pair render={(live, flip) =>
    <button className={`wf-list-item${tallyClass(live && 'air')}`} style={{ marginTop: 0, borderWidth: '0 0 1px 0', padding: '6px 12px' }} onClick={flip}>
      <Img w={110} label="▶"/>
      <Col grow gap={4}>
        <Row center gap={6}><b className="wf-grow">Countdown 10s</b>{live ? <b>0:04 / −0:06</b> : <Muted>0:08 of 0:12</Muted>}</Row>
        <TrimBar live={live}/>
        <Row gap={4}><Tag>From 0:02</Tag><Tag>To 0:10</Tag><Tag>On confidence</Tag></Row>
      </Col>
    </button>}/></Frame>;
}
