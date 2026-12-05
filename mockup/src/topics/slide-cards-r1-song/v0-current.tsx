import { Fragment } from 'react';
import { Btn, Col, Row } from '../../kit';
import { Frame, LineBtn, PartLabel, Title } from '../_slide-cards/frame';
import { graphicsAt, parts, song, steps, useSong } from './song';

export const title = 'Current song';
export const idea = 'Today: title bar, a rail label per part (VERSE 1, CHORUS…), every line numbered 1 to n, and ✦ graphic buttons on a strip under their line. Repeated choruses are printed in full each time.';

export default function Variant() {
  const s = useSong();
  return <Frame>
    <Title>{song.title}</Title>
    {parts.map(p => <Col key={p.start} gap={0}>
      <PartLabel>{p.name}</PartLabel>
      {steps(p.start, p.count).map(i => <Fragment key={i}>
        <LineBtn code={i + 1} tally={s.tally(i)} onClick={() => s.cue(i)}>{song.slides[i].text}</LineBtn>
        {graphicsAt(i).length > 0 && <Row gap={2} style={{ padding: '2px 0 2px 46px', borderBottom: '1px solid var(--ink)' }}>
          {graphicsAt(i).map(g => <Btn key={g.id} small on={s.graphic === g.id} onClick={() => s.toggle(g.id)}>✦ {g.label}{s.graphic === g.id && ' ON AIR'}</Btn>)}
        </Row>}
      </Fragment>)}
    </Col>)}
  </Frame>;
}
