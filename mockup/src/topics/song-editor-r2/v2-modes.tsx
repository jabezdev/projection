import { useState } from 'react';
import { Col, Muted, Row, Segmented, Spacer } from '../../kit';
import { BackgroundPick, Canvas, Filmstrip, Found, Frame, GraphicProps, Order, SheetText, useSheet } from './shell';

export const title = 'Words / Screen modes';
export const idea = 'Two modes of the same song behind a switch in the bar. Words is the text sheet you picked, full width. Screen is “Edit on the screen”: big slide, filmstrip, graphics panel. The selected slide carries over between them.';

export default function Variant() {
  const s = useSheet();
  const [mode, setMode] = useState('Words');
  return <Frame s={s} extra={<Segmented options={['Words', 'Screen']} value={mode} onChange={setMode}/>}>
    {mode === 'Words' ? <>
      <Order s={s}/>
      <Row grow gap={12}>
        <Found s={s} w={180}/>
        <SheetText s={s}/>
        <Col w={300} gap={8}>
          <Canvas s={s} size={14} hint={false}/>
          <BackgroundPick/>
          <Muted>✦ graphics are edited in Screen mode. The ✦ next to a part says it has one.</Muted>
        </Col>
      </Row>
    </> : <>
      <Row center gap={6}><Order s={s}/><Spacer/></Row>
      <Row grow gap={12}>
        <Col grow gap={6}><Canvas s={s} size={30}/></Col>
        <Col w={320} gap={8}><GraphicProps s={s}/><BackgroundPick/><Muted>Typing on the slide here edits the same words as the text sheet.</Muted></Col>
      </Row>
      <Filmstrip s={s} h={110}/>
    </>}
  </Frame>;
}
