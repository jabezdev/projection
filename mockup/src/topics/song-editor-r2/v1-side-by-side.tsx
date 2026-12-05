import { Col, Muted, Row } from '../../kit';
import { BackgroundPick, Canvas, Filmstrip, Found, Frame, GraphicProps, Order, SheetText, useSheet } from './shell';

export const title = 'Text and screen side by side';
export const idea = 'One screen, both at once: the text sheet on the left with what it found, the live slide on the right following your caret, and the graphic for that slide edited right on it. A filmstrip in sung order runs along the bottom.';

export default function Variant() {
  const s = useSheet();
  return <Frame s={s}>
    <Order s={s}/>
    <Row grow gap={12}>
      <Found s={s}/>
      <SheetText s={s}/>
      <Col w={560} gap={8} scroll>
        <Canvas s={s}/>
        <GraphicProps s={s}/>
        <BackgroundPick/>
        <Muted>The slide follows the caret in the text. Click a ✦ in the filmstrip to jump to it.</Muted>
      </Col>
    </Row>
    <Filmstrip s={s}/>
  </Frame>;
}
