import { useState } from 'react';
import { Btn, Col, Muted, Row } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { Editor } from '../_song-editor-r4/shell';
import { CueCanvas, CueProps, CueRow, useCues, ZoomBar, Zoomed } from '../_song-editor-r5/cues';

export const title = 'Cue list over a zoomable timeline';
export const idea = 'Cue list on the left, in the order things happen, with unplaced cues at the bottom. Select a loose cue and click a spot on the timeline to place it on a section, slide or line (the zoom decides which). Each placed cue is set to fire automatically (▼) or to wait for the operator (◆).';

export default function Variant() {
  const s = useSheet();
  const cx = useCues(s);
  const [zoom, setZoom] = useState('Lines');
  const placed = cx.order.filter(c => c.place);
  const loose = cx.order.filter(c => !c.place);
  return <Editor s={s} page={2}>
    <Row grow gap={12}>
      <Col w={300} gap={4} scroll>
        <Row center><b className="wf-grow">Cues</b><Btn small onClick={cx.add}>+ Cue</Btn></Row>
        {placed.map((c, i) => <CueRow key={c.id} cx={cx} c={c} n={i + 1}/>)}
        <Muted>NOT PLACED, select, then click the timeline</Muted>
        {loose.map((c, i) => <CueRow key={c.id} cx={cx} c={c} n={placed.length + i + 1}/>)}
        <Muted>Drag to reorder. The operator’s Graphics key fires the next ◆ or loose cue.</Muted>
      </Col>
      <CueCanvas s={s} cx={cx}/>
      <Col grow scroll><CueProps s={s} cx={cx}/></Col>
    </Row>
    <Col gap={4} style={{ borderTop: '2px solid #111', paddingTop: 6 }}>
      <ZoomBar zoom={zoom} setZoom={setZoom} cx={cx}/>
      <Zoomed s={s} cx={cx} zoom={zoom}/>
    </Col>
  </Editor>;
}
