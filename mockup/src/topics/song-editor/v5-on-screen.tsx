import { Box, Btn, Col, Muted, Output, Pop, Row, Spacer, Tag } from '../../kit';
import { slidesOf } from '../../data/library';
import { Arrangement, BackgroundPick, Credits, EditorBar, Frame, Graphics, PartPalette, useSong } from './shell';

export const title = 'Edit on the screen';
export const idea = 'Bold: no text boxes. A big projection-sized slide in the middle where you type straight onto the picture, a filmstrip of every slide in sung order underneath, and parts, look and graphics in a slim side panel.';

export default function Variant() {
  const s = useSong();
  const strip = s.order.flatMap(code => slidesOf(s.parts.find(p => p.code === code)!).map((text, slide) => ({ code, slide, text })));
  return <Frame>
    <EditorBar s={s} extra={<Pop label="Credits ▾" right><Credits/></Pop>}/>
    <Row grow gap={12}>
      <Col w={240} scroll gap={8}>
        <b>Parts</b>
        {s.parts.map(p => <div key={p.code} className={`wf-list-item${s.at.code === p.code ? ' is-sel' : ''}`} onClick={() => s.look(p.code)}><Tag>{p.code}</Tag><span className="wf-grow">{p.name}</span><Muted>{slidesOf(p).length}</Muted></div>)}
        <PartPalette s={s}/>
        <b>Order</b>
        <Arrangement s={s}/>
        <BackgroundPick s={s}/>
      </Col>
      <Col grow gap={8}>
        <Row center gap={4}><Tag>{s.part.code}</Tag><b>{s.part.name}</b><Muted>slide {s.at.slide + 1} of {slidesOf(s.part).length}</Muted><Spacer/><Btn small>⇥ Split</Btn><Btn small>⇤ Merge</Btn><Btn small>+ Slide after</Btn></Row>
        <Output name={`Projection, ${s.background}`}>
          <div contentEditable suppressContentEditableWarning style={{ whiteSpace: 'pre-line', fontSize: 26, fontWeight: 700, outline: '1.5px dashed #777', padding: 8 }}>{s.text}</div>
        </Output>
        <Row center gap={6}><Muted>Click the words to type. Enter = new line, Ctrl+Enter = new slide.</Muted><Spacer/><Btn small>Confidence view</Btn></Row>
      </Col>
      <Col w={260} gap={8}><Graphics s={s}/></Col>
    </Row>
    <Box flat h={110}>
      <Row gap={4} scroll style={{ padding: 6 }}>
        {strip.map((x, i) => <Col key={i} w={150} gap={2} style={{ cursor: 'pointer' }}>
          <div className={s.at.code === x.code && s.at.slide === x.slide ? 'is-sel' : undefined} onClick={() => s.look(x.code, x.slide)}><Output name={`${x.code}/${x.slide + 1}`}><span style={{ fontSize: 9, whiteSpace: 'pre-line' }}>{x.text}</span></Output></div>
        </Col>)}
      </Row>
    </Box>
  </Frame>;
}
