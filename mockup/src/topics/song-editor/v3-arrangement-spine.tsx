import { useState } from 'react';
import { Box, Btn, Col, Field, Muted, Row, Segmented, Spacer, Tag } from '../../kit';
import { slidesOf } from '../../data/library';
import { BackgroundPick, Credits, EditorBar, Frame, Graphics, PartPalette, Preview, useSong } from './shell';

export const title = 'Arrangement spine';
export const idea = 'The sung order is the main spine across the top, as big blocks sized by slide count; click a block to edit that part below. A song can keep several named arrangements (Full, Short, Acoustic) to pick per service.';

export default function Variant() {
  const s = useSong();
  const [arr, setArr] = useState('Full');
  return <Frame>
    <EditorBar s={s}/>
    <Row center gap={6}><Muted>Arrangement</Muted><Segmented options={['Full', 'Short', 'Acoustic']} value={arr} onChange={setArr}/><Btn small>+ New</Btn><Spacer/><Muted>Services pick one; Full is the default</Muted></Row>
    <Row gap={2} style={{ border: '1.5px solid #111', padding: 4 }}>
      {s.order.map((code, i) => {
        const part = s.parts.find(p => p.code === code)!;
        return <Box key={i} grow={slidesOf(part).length} tally={s.at.code === code && 'sel'} onClick={() => s.look(code)}>
          <Row center gap={4}><b>⠿ {code}</b><Spacer/><Muted>{slidesOf(part).length}</Muted><span onClick={e => { e.stopPropagation(); s.setOrder(s.order.filter((_, j) => j !== i)); }}>×</span></Row>
          <Muted>{part.lyrics.split('\n')[0]}</Muted>
        </Box>;
      })}
    </Row>
    <Row center gap={4}><Muted>Drag a part into the spine:</Muted>{s.parts.map(p => <Btn key={p.code} small onClick={() => s.setOrder([...s.order, p.code])}>⠿ {p.code}</Btn>)}<Spacer/><PartPalette s={s}/></Row>
    <Row grow gap={12}>
      <Col grow gap={6}>
        <Row center gap={6}><Tag>{s.part.code}</Tag><Field value={s.part.name}/><Muted>{slidesOf(s.part).length} slides, sung {s.order.filter(c => c === s.part.code).length}× in {arr}</Muted><Spacer/><Btn small>● Colour</Btn><Btn small>Delete part</Btn></Row>
        <Field grow area={16} value={s.part.lyrics} onChange={v => s.setLyrics(s.part.code, v)}/>
        <Muted>Edits change every place this part is sung.</Muted>
      </Col>
      <Col w={400} scroll gap={8}>
        <Preview s={s}/>
        <BackgroundPick s={s}/>
        <Graphics s={s} compact/>
        <Credits/>
      </Col>
    </Row>
  </Frame>;
}
