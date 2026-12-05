import { useState } from 'react';
import { Box, Btn, Col, Grid, Muted, Note, Row, Screen, Tabs } from '../../kit';
import { AddItemMenu, LayerKeys, ProjectionKeys, ProjectionPreview, ScheduleList, ServiceHeader, SlideStream } from '../../blocks';
import { useOperator } from '../../data/operator';
import { entryId, entryTitle } from '../../data/library';
import { Facts, Search, Thumb, useLibrary } from '../library/shell';
import { collections, Sidebar, smart, types, useView } from './shell';

export const title = 'Docked, sidebar folds';
export const idea = 'The pick lives as a Library tab in the operator’s middle column. Its sidebar folds to a thin rail of initials so tiles keep room, and you drag straight into the schedule. The full dialog is still one click away.';

export default function Variant() {
  const op = useOperator();
  const lib = useLibrary(null);
  const v = useView();
  const [tab, setTab] = useState('Library');
  const [open, setOpen] = useState(false);
  const list = lib.list.filter(v.test);
  const rail = [...types, ...smart].map(([name]) => name).concat(collections);
  return <Screen>
    <Row grow gap={0}>
      <Box w={320} scroll>
        <ServiceHeader/>
        <Row center gap={4}><b className="wf-grow">Schedule</b><AddItemMenu/></Row>
        <Row center style={{ border: '2px dashed #111', padding: 6 }}><Muted>Drop here to insert</Muted></Row>
        <ScheduleList op={op} keys={false}/>
      </Box>
      <Box grow>
        <Row center gap={6}><Tabs tabs={['Slides', 'Library']} active={tab} onChange={setTab}/><span className="wf-grow"/>{tab === 'Library' && <Btn small>⤢ Full library</Btn>}</Row>
        {tab === 'Slides' ? <Col grow scroll><SlideStream op={op}/></Col> : <Row grow gap={8}>
          {open ? <Col gap={4}><Btn small onClick={() => setOpen(false)}>« Fold</Btn><Sidebar v={v} w={180} hint=""/></Col>
            : <Col w={44} gap={2} scroll>
                <Btn small onClick={() => setOpen(true)}>»</Btn>
                {rail.map(name => <Btn key={name} small on={v.view === name} title={name} onClick={() => v.setView(name)}>{name.slice(0, 2)}</Btn>)}
              </Col>}
          <Col grow gap={6}>
            <Row center gap={4}><Search lib={lib} placeholder={`Search ${v.view}…`}/><Btn small>+ New song</Btn><Btn small>Import…</Btn></Row>
            <Col grow scroll>
              <Grid cols={open ? 3 : 4} gap={10}>{list.map(e => <Col key={entryId(e)} gap={2}>
                <Thumb entry={e} tally={lib.selected === entryId(e) && 'sel'} onClick={() => lib.pick(e)}/>
                <Row center gap={2}><span className="wf-grow">⠿ <b>{entryTitle(e)}</b></span><Btn small title="Add after on air">+</Btn></Row>
              </Col>)}</Grid>
            </Col>
            {lib.current && <Row gap={8} style={{ borderTop: '1.5px solid #111', paddingTop: 6 }}>
              <Col grow><Facts entry={lib.current}/></Col>
              <Col w={160} gap={4}><Btn small>+ Add at end</Btn><Btn small>Show now</Btn>{lib.current.type === 'song' && <Btn small>Edit song…</Btn>}</Col>
            </Row>}
          </Col>
        </Row>}
      </Box>
      <Box w={360}>
        <b>PROJECTION</b>
        <ProjectionPreview op={op}/>
        <ProjectionKeys op={op}/>
        <LayerKeys op={op}/>
        <Note>Prep happens in the full library; this tab is for grabbing something mid-service.</Note>
      </Box>
    </Row>
  </Screen>;
}
