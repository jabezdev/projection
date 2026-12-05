import { useState } from 'react';
import { Btn, Col, Field, Modal, Muted, Row, Spacer, Tag } from '../../kit';
import { BackgroundPick, Canvas, Found, Frame, GraphicProps, Order, useSheet } from './shell';

export const title = 'Graphics written in the text';
export const idea = 'Graphics live in the sheet as a marker line, “✦ RISE (Bold sweep, 6s)”, right under the lyric line they fire on, so the whole song including graphics can be pasted, copied or read at a glance. Clicking a marker opens the on-screen editor in a popup.';

export default function Variant() {
  const s = useSheet();
  const [open, setOpen] = useState(false);
  const [text, setText] = useState(() => s.text.replace('Rise, rise, the dawn has come\n', 'Rise, rise, the dawn has come\n✦ RISE (Bold sweep, 6s)\n').replace('You are faithful, You are near\n', 'You are faithful, You are near\n✦ FAITHFUL (Glow word)\n'));
  return <Frame s={s}>
    <Order s={s}/>
    <Row grow gap={12}>
      <Found s={s}/>
      <Col grow gap={4}>
        <Row center gap={6}><b>Lyrics</b><Muted>A line starting with ✦ is a graphic for the line above. Type ** or press Ctrl+G to add one.</Muted></Row>
        <Field grow area={26} value={text} onChange={setText}/>
      </Col>
      <Col w={330} gap={8}>
        <Muted>GRAPHICS IN THIS SONG</Muted>
        {s.cues.map(c => <div key={c.id} className="wf-list-item" onClick={() => { s.look(c.code, c.slide); s.setSel(c.id); setOpen(true); }}>
          ✦ <b>{c.label}</b><Tag>{c.code},{c.slide + 1}</Tag><span className="wf-grow wf-muted">{c.look}{c.out ? `, ${c.out}s` : ''}</span><Btn small>Edit on screen</Btn>
        </div>)}
        <Canvas s={s} size={12} hint={false}/>
        <BackgroundPick/>
        <Muted>Markers in the text are highlighted like links; hovering shows the graphic.</Muted>
      </Col>
    </Row>
    <Modal open={open} onClose={() => setOpen(false)} title={`✦ ${s.cue?.label ?? ''} on ${s.at.code}/${s.at.slide + 1}`} w={900}>
      <Row gap={12}>
        <Col grow><Canvas s={s} size={22}/></Col>
        <Col w={280} gap={8}><GraphicProps s={s}/><Spacer/><Btn on onClick={() => setOpen(false)}>Done, writes back to the text</Btn></Col>
      </Row>
    </Modal>
  </Frame>;
}
