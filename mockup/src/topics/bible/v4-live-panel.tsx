import { useState } from 'react';
import { Box, Btn, Col, Field, Grid, Img, Muted, Row, Screen, Spacer, Tabs } from '../../kit';
import { refLabel } from '../../data/bible';
import { Hints, SlideCard, Versions, useBible, useKeepInView } from './shell';

export const title = 'Bible in the slides column';
export const idea = 'No popup. Bible is a tab in the middle column next to the service’s slides. Every verse of the chapter is already a slide: click selects, double-click puts it on air (same rule as the schedule), arrows keep going past the range. Add to schedule saves the picked range as an item.';

export default function Variant() {
  const b = useBible();
  const keep = useKeepInView(b);
  const [tab, setTab] = useState('Bible');
  const [query, setQuery] = useState('John 3');
  return <Screen>
    <Row grow gap={8} style={{ padding: 8 }}>
      <Box w={300} title="Schedule"><Muted>(left column as today)</Muted>{['Welcome', 'Song: Way Maker', 'Song: Goodness of God', ...b.added.map(a => `Bible: ${a}`)].map(x => <Box key={x} flat>{x}</Box>)}</Box>
      <Col grow gap={6}>
        <Tabs tabs={['Slides', 'Bible']} active={tab} onChange={setTab}/>
        {tab === 'Slides' ? <Muted>(the on-air item’s slides, as today)</Muted> : <>
          <Row gap={6} center>
            <Field grow placeholder="jn 3, awit 23:1-4, or words" value={query} onChange={q => { setQuery(q); b.typed(q); }}/>
            <Btn small onClick={() => b.ref && b.setRef({ ...b.ref, chapter: Math.max(1, b.ref.chapter - 1) })}>‹ Chapter</Btn>
            <Btn small onClick={() => b.ref && b.setRef({ ...b.ref, chapter: b.ref.chapter + 1 })}>Chapter ›</Btn>
          </Row>
          <Row center gap={6}><Versions b={b}/><Spacer/><Muted>Picked: {b.label}</Muted><Btn small onClick={b.add}>+ Add to schedule</Btn><Btn small tally="next" onClick={() => b.show()}>Show now</Btn></Row>
          <Col grow scroll>
            <Grid cols={3} gap={6}>{b.verses.map(v => <div key={v} ref={v === b.ref?.from ? keep : undefined}><SlideCard b={b} verse={v} onClick={() => b.pickVerse(v)} onDouble={() => { b.pickVerse(v); b.show(v); }}/></div>)}</Grid>
          </Col>
          <Hints items={[['Click', 'select'], ['Shift+click', 'range'], ['Double-click', 'on air'], ['→ / Space', 'next verse on air'], ['Ctrl+B', 'jump here']]}/>
        </>}
      </Col>
      <Box w={300} title="Outputs">
        <Img label={b.onAir ? `On air: ${refLabel(b.onAir.ref).split(':')[0]}:${b.onAir.verse}` : 'Projection'}/>
        <Muted>(right column as today)</Muted>
      </Box>
    </Row>
  </Screen>;
}
