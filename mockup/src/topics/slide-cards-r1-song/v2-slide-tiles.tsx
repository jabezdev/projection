import { Btn, Col, Grid, Row, tallyClass } from '../../kit';
import { Frame, Title } from '../_slide-cards/frame';
import { graphicsAt, parts, song, steps, useSong } from './song';

export const title = 'Slide tiles per part';
export const idea = 'Each part is one row: its name in a narrow label column, then its slides as small 16:9 screens showing the words as they will look. Graphics are a ✦ key under the tile they belong to. Reads like the projection, not like a list.';

export default function Variant() {
  const s = useSong();
  return <Frame>
    <Title>{song.title}</Title>
    {parts.map(p => <Row key={p.start} gap={0} style={{ borderBottom: '1px solid var(--ink)' }}>
      <b style={{ width: 80, flexShrink: 0, padding: 8, borderRight: '4px solid var(--ink)' }}>{p.name}</b>
      <Grid cols={3} gap={6} style={{ padding: 6, flex: '1 1 0' }}>
        {steps(p.start, p.count).map(i => <Col key={i} gap={2}>
          <button className={`wf-btn${tallyClass(s.tally(i))}`} style={{ aspectRatio: '16 / 9', flexDirection: 'column', whiteSpace: 'pre-line', fontSize: 11 }} onClick={() => s.cue(i)}>
            {song.slides[i].text}
          </button>
          {graphicsAt(i).map(g => <Btn key={g.id} small on={s.graphic === g.id} onClick={() => s.toggle(g.id)}>✦ {g.label}</Btn>)}
        </Col>)}
      </Grid>
    </Row>)}
  </Frame>;
}
