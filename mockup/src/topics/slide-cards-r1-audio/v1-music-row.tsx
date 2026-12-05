import { Btn, Col, Muted, Row, Slider, Tag } from '../../kit';
import { Frame, Pair } from '../_slide-cards/frame';

export const title = 'Music row';
export const idea = 'No picture: a music row with ♪, title, length and a progress bar, and play, fade and stop right on it. A “music layer” tag says it keeps playing under the slides, unlike a video.';

export default function Variant() {
  return <Frame><Pair render={(live, flip) =>
    <Row center gap={10} style={{ padding: '8px 12px', borderBottom: '1px solid var(--ink)', borderLeft: live ? '6px solid var(--ink)' : undefined }}>
      <b style={{ fontSize: 20 }}>♪</b>
      <Col grow gap={3}>
        <Row center gap={6}><b className="wf-grow">Offering music</b><Tag>music layer</Tag><Tag>Loops</Tag></Row>
        <Row center gap={6}><Muted>{live ? '1:12' : '0:00'}</Muted><Slider grow value={live ? 32 : 0}/><Muted>3:42</Muted></Row>
      </Col>
      <Btn on={live} onClick={flip}>{live ? '❚❚' : '▶'}</Btn><Btn disabled={!live}>Fade</Btn><Btn disabled={!live} onClick={flip}>■</Btn>
    </Row>}/></Frame>;
}
