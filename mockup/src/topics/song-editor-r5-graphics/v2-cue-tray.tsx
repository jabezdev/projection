import { useState } from 'react';
import { Btn, Col, Muted, Row, Tag } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { Editor } from '../_song-editor-r4/shell';
import { CueCanvas, CueProps, useCues, ZoomBar, Zoomed } from '../_song-editor-r5/cues';

export const title = 'Cue tray above the timeline';
export const idea = 'The cue list is a tray of chips sitting right on top of the timeline, so writing a cue and dropping it into place happen in one spot. Loose cues stay in the tray; placed ones show where they went. The slide and the cue settings get the rest of the screen.';

export default function Variant() {
  const s = useSheet();
  const cx = useCues(s);
  const [zoom, setZoom] = useState('Slides');
  return <Editor s={s} page={2}>
    <Row grow gap={12}>
      <CueCanvas s={s} cx={cx} w={700} scale={0.32}/>
      <Col grow scroll><CueProps s={s} cx={cx}/></Col>
    </Row>
    <Col gap={4} style={{ borderTop: '2px solid #111', paddingTop: 6 }}>
      <Row wrap center gap={4}>
        <b>Cue tray</b>
        {cx.order.map((c, i) => <div key={c.id} onClick={() => { cx.select(c.id); if (c.place) cx.go(c.place.at); }}
          style={{ border: c.place ? '1.5px solid #111' : '2px dashed #111', padding: '2px 6px', cursor: 'pointer', fontSize: 11, background: cx.sel === c.id ? '#111' : '#fff', color: cx.sel === c.id ? '#fff' : '#111' }}>
          ⠿ {i + 1}, {c.label} <span style={{ opacity: .7 }}>{c.place ? (c.fire === 'auto' ? '▼' : '◆') : 'loose'}</span>
        </div>)}
        <Btn small onClick={cx.add}>+ Cue</Btn>
        {cx.c && <Tag>{cx.where(cx.c)}</Tag>}
      </Row>
      <Muted>Drag a chip down onto a section, slide or line. Drag it back up to make it loose again.</Muted>
      <ZoomBar zoom={zoom} setZoom={setZoom} cx={cx}/>
      <Zoomed s={s} cx={cx} zoom={zoom}/>
    </Col>
  </Editor>;
}
