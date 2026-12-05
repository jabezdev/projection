import { useState } from 'react';
import { Box, Btn, Col, Field, H, Muted, Row, Screen, Spacer, Tabs } from '../../kit';
import { parseRef, refLabel, type Ref } from '../../data/bible';
import { Actions, Slides, Versions, useBible } from './shell';

export const title = 'Sermon verses ready';
export const idea = 'Built for the service flow: before it starts, paste the pastor’s notes and every reference in them becomes a ready passage. During the sermon each one is one click away, with Recent for repeats. A lookup box on top catches the verse nobody planned.';

const notes = 'Main text John 3:16-17. Then Psalm 23:1-4, Romans 8:28 and Gen 1:1-3. Close with Jn 3:16.';

export default function Variant() {
  const b = useBible();
  const [tab, setTab] = useState('This service');
  const [pasted, setPasted] = useState(notes);
  const [quick, setQuick] = useState('');
  const found = [...pasted.matchAll(/((?:\d\s*)?[A-Z][a-z]+\.?\s*\d+(?::\d+(?:-\d+)?)?)/g)].map(m => parseRef(m[1].replace('.', ''))).filter((r): r is Ref => !!r);
  const recent = ['Philippians 4:13', 'Jeremiah 29:11', 'John 3:16'];
  return <Screen>
    <Box grow style={{ margin: 16 }} title="Bible" actions={<Row gap={8}><Versions b={b}/><Btn small>✕</Btn></Row>}>
      <Row grow gap={12}>
        <Col w={380} gap={6}>
          <Field placeholder="Quick lookup: jn 3:16 or words" value={quick} onChange={q => { setQuick(q); b.typed(q); }}/>
          <Tabs tabs={['This service', 'Recent', 'Paste notes']} active={tab} onChange={setTab}/>
          {tab === 'Paste notes' && <Col gap={6} grow>
            <Muted>Paste the sermon outline or a message from the pastor. References are picked out.</Muted>
            <Field area={8} value={pasted} onChange={setPasted}/>
            <Muted>Found {found.length}: {found.map(refLabel).join(', ')}</Muted>
            <Btn onClick={() => setTab('This service')}>Use these {found.length}</Btn>
          </Col>}
          {tab === 'This service' && <Col grow scroll gap={4}>
            {found.map((r, i) => <Box key={i} flat tally={b.label === refLabel(r) ? 'sel' : undefined} onClick={() => b.setRef(r)}>
              <Row center gap={6}><b>{i + 1}.</b><b className="wf-grow">{refLabel(r)}</b>{b.onAir && refLabel(b.onAir.ref) === refLabel(r) && <Muted>on air</Muted>}<Btn small tally="next" onClick={() => { b.setRef(r); b.show(r.from); }}>Show</Btn></Row>
            </Box>)}
            <Row><Spacer/><Muted>Drag to reorder, saved with the service</Muted></Row>
          </Col>}
          {tab === 'Recent' && <Col gap={4}>{recent.map(x => <Box key={x} flat onClick={() => b.typed(x)}><Row><span className="wf-grow">{x}</span><Muted>last week</Muted></Row></Box>)}</Col>}
        </Col>
        <Col grow gap={6}>
          <H>Slides</H>
          <Slides b={b} cols={2}/>
        </Col>
      </Row>
      <Actions b={b}/>
    </Box>
  </Screen>;
}
