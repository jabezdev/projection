import { Btn, Col, Muted, Row } from '../../kit';
import { Frame, LineBtn, Title } from '../_slide-cards/frame';
import { graphicsAt, parts, song, steps, useSong } from './song';

export const title = 'Bracket and cue lane';
export const idea = 'Three lanes: a bracket on the left spans each part with its code at the top, the lyric lines in the middle, and a graphics lane on the right where each ✦ key lines up with its line. Graphics not tied to a line sit at the top of the lane.';

export default function Variant() {
  const s = useSong();
  return <Frame>
    <Title right={<Btn small on={s.graphic === 'loose'} onClick={() => s.toggle('loose')}>✦ WELCOME</Btn>}>{song.title}</Title>
    <Row gap={0} style={{ padding: '2px 12px', borderBottom: '1px solid var(--ink)' }}><Muted>part</Muted><span className="wf-grow"/><Muted>graphics lane</Muted></Row>
    {parts.map(p => <Row key={p.start} gap={0} style={{ borderBottom: '1.5px solid var(--ink)' }}>
      <div style={{ width: 44, flexShrink: 0, padding: '6px 0 6px 8px', borderRight: '4px solid var(--ink)' }}><b>{p.code}</b></div>
      <Col grow gap={0}>
        {steps(p.start, p.count).map(i => <Row key={i} gap={0}>
          <Col grow gap={0}><LineBtn codeWidth={0} tally={s.tally(i)} onClick={() => s.cue(i)}>{song.slides[i].text}</LineBtn></Col>
          <Col gap={2} w={130} style={{ padding: 4, borderLeft: '1px dashed var(--ink)' }}>
            {graphicsAt(i).map(g => <Btn key={g.id} small wide on={s.graphic === g.id} onClick={() => s.toggle(g.id)}>✦ {g.label}</Btn>)}
          </Col>
        </Row>)}
      </Col>
    </Row>)}
  </Frame>;
}
