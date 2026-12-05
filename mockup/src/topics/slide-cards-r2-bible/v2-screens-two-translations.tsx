import { useState } from 'react';
import { Col, Grid, Lines, Muted, Row, Segmented, tallyClass } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { reference, slides, translation } from '../slide-cards-r1-bible/verses';

export const title = 'Screens with translation switch';
export const idea = 'A KJV / ABTAG / Both switch in the title bar controls both views: in Screens mode, Both draws the two translations split on each 16:9 tile with their captions.';

export default function Variant() {
  const live = useLive(3);
  const [view, setView] = useState('Screens');
  const [lang, setLang] = useState('Both');
  const both = lang === 'Both';
  return <Frame>
    <Title right={<Row center gap={4}>
      <Segmented options={[translation, 'ABTAG', 'Both']} value={lang} onChange={setLang}/>
      <Segmented options={['Verses', 'Screens']} value={view} onChange={setView}/>
    </Row>}>† {reference}</Title>
    {view === 'Verses' ? <>
      <Row gap={0} style={{ padding: '2px 8px', borderBottom: '1px solid var(--ink)' }}>
        <span style={{ width: 40 }}/><Muted>{lang === 'ABTAG' ? 'ABTAG' : translation}</Muted>
        {both && <><span className="wf-grow"/><Muted>ABTAG</Muted><span style={{ width: 200 }}/></>}
      </Row>
      {slides.map((s, i) => <button key={i} className={`wf-list-item${tallyClass(live.tally(i))}`} style={{ marginTop: 0, borderWidth: '0 0 1px 0', alignItems: 'flex-start' }} onClick={() => live.cue(i)}>
        <b style={{ width: 32, flexShrink: 0 }}>{s.v}</b>
        <span className="wf-grow">{lang === 'ABTAG' ? <Lines n={2}/> : s.text}</span>
        {both && <Col w={240} style={{ paddingLeft: 8, borderLeft: '1px dashed var(--ink)' }}><Lines n={2}/></Col>}
      </button>)}
    </> : <Grid cols={both ? 2 : 3} gap={6} style={{ padding: 8 }}>
      {slides.map((s, i) => <button key={i} className={`wf-btn${tallyClass(live.tally(i))}`} onClick={() => live.cue(i)}
        style={{ aspectRatio: '16 / 9', flexDirection: 'column', justifyContent: 'space-between', whiteSpace: 'normal', fontSize: 10, padding: 6 }}>
        <Row gap={6} style={{ width: '100%', textAlign: 'left', flex: 1 }}>
          <span style={{ flex: 1 }}>{lang === 'ABTAG' ? <Lines n={3}/> : s.text}</span>
          {both && <Col style={{ flex: 1, paddingLeft: 6, borderLeft: '1px dashed var(--ink)' }}><Lines n={3}/></Col>}
        </Row>
        <b style={{ alignSelf: 'flex-end', fontSize: 9 }}>Psalm 23:{s.v} ({both ? `${translation} / ABTAG` : lang})</b>
      </button>)}
    </Grid>}
  </Frame>;
}
