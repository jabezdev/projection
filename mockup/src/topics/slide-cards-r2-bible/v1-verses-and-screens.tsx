import { useState } from 'react';
import { Col, Grid, Lines, Muted, Row, Segmented, Tag, tallyClass } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { reference, slides, translation } from '../slide-cards-r1-bible/verses';

export const title = 'Verses or screens toggle';
export const idea = 'Defaults to the verse gutter with two translations side by side; a Verses / Screens switch in the title bar flips to 16:9 projected screens with the verse caption at the bottom.';

export default function Variant() {
  const live = useLive(3);
  const [view, setView] = useState('Verses');
  return <Frame>
    <Title right={<Row center gap={4}><Tag>{translation}</Tag><Tag>+ ABTAG</Tag><Segmented options={['Verses', 'Screens']} value={view} onChange={setView}/></Row>}>† {reference}</Title>
    {view === 'Verses' ? <>
      <Row gap={0} style={{ padding: '2px 8px', borderBottom: '1px solid var(--ink)' }}><span style={{ width: 40 }}/><Muted>{translation}</Muted><span className="wf-grow"/><Muted>ABTAG</Muted><span style={{ width: 200 }}/></Row>
      {slides.map((s, i) => <button key={i} className={`wf-list-item${tallyClass(live.tally(i))}`} style={{ marginTop: 0, borderWidth: '0 0 1px 0', alignItems: 'flex-start' }} onClick={() => live.cue(i)}>
        <b style={{ width: 32, flexShrink: 0 }}>{s.v}</b>
        <span className="wf-grow">{s.text}</span>
        <Col w={240} style={{ paddingLeft: 8, borderLeft: '1px dashed var(--ink)' }}><Lines n={2}/></Col>
      </button>)}
    </> : <>
      <Grid cols={3} gap={6} style={{ padding: 8 }}>
        {slides.map((s, i) => <button key={i} className={`wf-btn${tallyClass(live.tally(i))}`} onClick={() => live.cue(i)}
          style={{ aspectRatio: '16 / 9', flexDirection: 'column', justifyContent: 'space-between', whiteSpace: 'normal', fontSize: 10, padding: 6 }}>
          <span>{s.text}</span><b style={{ alignSelf: 'flex-end', fontSize: 9 }}>Psalm 23:{s.v} ({translation})</b>
        </button>)}
      </Grid>
      <div style={{ padding: '0 12px 8px' }}><Muted>4a and 4b: one verse split because it is too long for one slide.</Muted></div>
    </>}
  </Frame>;
}
