import { Box, Btn, Col, Field, Muted, Output, Pop, Row, Spacer, Tag } from '../../kit';
import { slidesOf } from '../../data/library';
import { Arrangement, BackgroundPick, Credits, EditorBar, Frame, Graphics, PartPalette, Preview, useSong } from './shell';

export const title = 'Slide storyboard';
export const idea = 'Each part is a row of real slide cards, so you write straight into what will be projected and see line breaks and overflow as you type. Graphics sit on the slide card they fire under.';

export default function Variant() {
  const s = useSong();
  return <Frame>
    <EditorBar s={s} extra={<Pop label="Credits ▾" right><Credits/></Pop>}/>
    <Row center gap={6}><Muted>Arrangement</Muted><Arrangement s={s}/><Spacer/><BackgroundPick s={s}/></Row>
    <Row grow gap={12}>
      <Col grow scroll gap={10}>
        {s.parts.map(p => <Col key={p.code} gap={4}>
          <Row center gap={6}><Tag>{p.code}</Tag><b>{p.name}</b><Muted>sung {s.order.filter(c => c === p.code).length}×</Muted><Spacer/><Btn small>●</Btn><Btn small>✕</Btn></Row>
          <Row gap={8} wrap>
            {slidesOf(p).map((text, i) => {
              const cue = s.song.cues.find(c => c.part === p.code && c.slide === i);
              return <Box key={i} w={250} tally={s.at.code === p.code && s.at.slide === i && 'sel'} onClick={() => s.look(p.code, i)}>
                <Output name={`${p.code}/${i + 1}`}><span style={{ whiteSpace: 'pre-line', fontSize: 11 }}>{text}</span></Output>
                <Field area={2} value={text}/>
                <Row center gap={4}>{cue ? <Tag round>✦ {cue.label}</Tag> : <Btn small>+ ✦</Btn>}<Spacer/><Btn small title="Split here">⇥</Btn><Btn small title="Merge with next">⇤</Btn></Row>
              </Box>;
            })}
            <Box w={120} dashed center><Btn small>+ Slide</Btn></Box>
          </Row>
        </Col>)}
        <PartPalette s={s}/>
      </Col>
      <Col w={360} gap={8}>
        <b>Selected slide</b>
        <Preview s={s}/>
        <Graphics s={s} compact/>
        <Muted>Too long for one slide? The card shows a red edge and offers to split.</Muted>
      </Col>
    </Row>
  </Frame>;
}
