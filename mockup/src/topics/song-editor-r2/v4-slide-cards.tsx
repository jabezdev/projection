import { Box, Btn, Col, Grid, Muted, Output, Row, Tag } from '../../kit';
import { BackgroundPick, Canvas, Found, Frame, GraphicProps, Order, SheetText, useSheet } from './shell';

export const title = 'Text, then slide cards';
export const idea = 'Text on the left, and the slides it makes on the right as cards grouped by part, rebuilt as you type. Click a card and it opens up in place into the on-screen editor with the graphic panel beneath it; click away and it folds back.';

export default function Variant() {
  const s = useSheet();
  return <Frame s={s}>
    <Order s={s}/>
    <Row grow gap={12}>
      <Found s={s} w={140}/>
      <Col w={430}><SheetText s={s}/></Col>
      <Col grow scroll gap={8}>
        {s.parts.map(p => <Col key={p.code} gap={4}>
          <Row center gap={4}><Tag>{p.code}</Tag><b className="wf-grow">{p.kind}</b><Muted>sung {s.order.filter(c => c === p.code).length}×</Muted></Row>
          {s.at.code === p.code
            ? <Box tally="sel"><Grid cols="2fr 1fr" gap={10}><Canvas s={s} size={20}/><GraphicProps s={s}/></Grid>
                <Row gap={4}>{p.slides.map((_, i) => <Btn key={i} small on={s.at.slide === i} onClick={() => s.look(p.code, i)}>{p.code},{i + 1}{s.cueAt(p.code, i) ? ' ✦' : ''}</Btn>)}</Row></Box>
            : <Grid cols={4} gap={6}>{p.slides.map((t, i) => <div key={i} style={{ cursor: 'pointer' }} onClick={() => s.look(p.code, i)}>
                <Output name={`${p.code}/${i + 1}${s.cueAt(p.code, i) ? ' ✦ ' + s.cueAt(p.code, i)!.label : ''}`}><span style={{ fontSize: 9, whiteSpace: 'pre-line' }}>{t}</span></Output>
              </div>)}</Grid>}
        </Col>)}
        <BackgroundPick/>
      </Col>
    </Row>
  </Frame>;
}
