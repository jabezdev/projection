import { useState } from 'react';
import { Btn, Col, Muted, Row } from '../../kit';
import { BackgroundPick, Canvas, Filmstrip, Found, Frame, GraphicProps, Order, SheetText, useSheet } from '../song-editor-r2/shell';

export const title = 'Picked: screen first';
export const idea = 'Bold: the on-screen editor is home; the text sheet is a drawer that slides out from the left for pasting and bulk edits. New songs open with the drawer out and an empty sheet; once pasted, you close it and work on the picture.';

export default function Variant() {
  const s = useSheet();
  const [drawer, setDrawer] = useState(true);
  return <Frame s={s} extra={<Btn on={drawer} onClick={() => setDrawer(!drawer)}>☰ Text {drawer ? '«' : '»'}</Btn>}>
    <Row grow gap={12}>
      {drawer && <Col w={520} gap={6} style={{ borderRight: '2px solid #111', paddingRight: 10, boxShadow: '6px 0 0 #ddd' }}>
        <Row gap={8} grow><Found s={s} w={130}/><SheetText s={s} rows={22}/></Row>
        <Muted>Esc closes. Edits show on the slide as you type.</Muted>
      </Col>}
      <Col grow gap={6}>
        <Order s={s}/>
        <Canvas s={s} size={drawer ? 18 : 30}/>
      </Col>
      <Col w={300} gap={8}><GraphicProps s={s}/><BackgroundPick/></Col>
    </Row>
    <Filmstrip s={s} h={110}/>
  </Frame>;
}
