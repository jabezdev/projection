import { useState } from 'react';
import { Btn, Col, Muted, Row } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { Editor } from '../_song-editor-r6/shell';
import { CueCanvas, CueProps, CueRow, PhaseBar, Transport, useCues, usePreview, ZoomBar, Zoomed } from '../_song-editor-r6/cues';

export const title = 'Player under the slide';
export const idea = 'The pick, with a small player right under the slide: reset, play or pause, jump to In, Hold or Out, and loop. Under it, a bar shows the selected graphic’s three phases at their lengths with a playhead. In, Hold and Out effects are set in the right panel.';

export default function Variant() {
  const s = useSheet();
  const cx = useCues(s);
  const pv = usePreview(cx.c);
  const [zoom, setZoom] = useState('Lines');
  const placed = cx.order.filter(c => c.place);
  const loose = cx.order.filter(c => !c.place);
  return <Editor s={s} page="Graphics">
    <Row grow gap={12}>
      <Col w={290} gap={4} scroll>
        <Row center><b className="wf-grow">Cues</b><Btn small onClick={cx.add}>+ Cue</Btn></Row>
        {placed.map((c, i) => <CueRow key={c.id} cx={cx} c={c} n={i + 1}/>)}
        <Muted>NOT PLACED: select, then click the timeline</Muted>
        {loose.map((c, i) => <CueRow key={c.id} cx={cx} c={c} n={placed.length + i + 1}/>)}
      </Col>
      <Col gap={6}>
        <CueCanvas s={s} cx={cx} w={560} scale={0.26} pv={pv}/>
        {cx.c && <><Transport pv={pv}/><PhaseBar c={cx.c} pv={pv}/></>}
      </Col>
      <Col grow scroll><CueProps s={s} cx={cx}/></Col>
    </Row>
    <Col gap={4} style={{ borderTop: '2px solid #111', paddingTop: 6 }}>
      <ZoomBar zoom={zoom} setZoom={setZoom} cx={cx}/>
      <Zoomed s={s} cx={cx} zoom={zoom} h={48}/>
    </Col>
  </Editor>;
}
