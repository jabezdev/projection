import { useState } from 'react';
import { Box, Btn, Col, Grid, Muted, Note, Row, Screen, Tabs } from '../../kit';
import { AddItemMenu, LayerKeys, ProjectionKeys, ProjectionPreview, ScheduleList, ServiceHeader, SlideStream } from '../../blocks';
import { useOperator } from '../../data/operator';
import { entryId, entryTitle } from '../../data/library';
import { Facts, FilterChips, Search, Thumb, useLibrary } from './shell';

export const title = 'Docked in the operator';
export const idea = 'No dialog: the library is a tab of the middle column, next to Slides. Drag a tile into the schedule, or click + to add it after the item on air, while the outputs stay in view.';

export default function Variant() {
  const op = useOperator();
  const lib = useLibrary(null);
  const [tab, setTab] = useState('Library');
  return <Screen>
    <Row grow gap={0}>
      <Box w={340} scroll>
        <ServiceHeader/>
        <Row center gap={4}><b className="wf-grow">Schedule</b><AddItemMenu/></Row>
        <Row center style={{ border: '2px dashed #111', padding: 6 }}><Muted>Drop here to insert, dragging “{lib.current ? entryTitle(lib.current) : 'Morning Light'}”</Muted></Row>
        <ScheduleList op={op} keys={false}/>
      </Box>
      <Box grow>
        <Tabs tabs={['Slides', 'Library']} active={tab} onChange={setTab}/>
        {tab === 'Slides' ? <Col grow scroll><SlideStream op={op}/></Col> : <>
          <Row center gap={4}><Search lib={lib}/><Btn small>+ New song</Btn><Btn small>Import…</Btn></Row>
          <Row center gap={6}><FilterChips lib={lib}/><Muted>1 missing</Muted><Btn small>Relink…</Btn></Row>
          <Col grow scroll>
            <Grid cols={4} gap={10}>{lib.list.map(e => <Col key={entryId(e)} gap={2}>
              <Thumb entry={e} tally={lib.selected === entryId(e) && 'sel'} onClick={() => lib.pick(e)}/>
              <Row center gap={2}><span className="wf-grow">⠿ <b>{entryTitle(e)}</b></span><Btn small title="Add after on air">+</Btn></Row>
            </Col>)}</Grid>
          </Col>
          {lib.current && <Row gap={8} style={{ borderTop: '1.5px solid #111', paddingTop: 6 }}>
            <Col grow><Facts entry={lib.current}/></Col>
            <Col w={170} gap={4}><Btn small>+ Add at end</Btn><Btn small>Show now (skip schedule)</Btn>{lib.current.type === 'song' && <Btn small>Edit song…</Btn>}<Btn small>Rename, Delete</Btn></Col>
          </Row>}
        </>}
      </Box>
      <Box w={380}>
        <b>PROJECTION</b>
        <ProjectionPreview op={op}/>
        <ProjectionKeys op={op}/>
        <LayerKeys op={op}/>
        <Note>Outputs stay live while browsing. Library tab remembers its search when you go back to Slides.</Note>
      </Box>
    </Row>
  </Screen>;
}
