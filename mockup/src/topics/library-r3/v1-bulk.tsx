import { useState } from 'react';
import { Box, Btn, Check, Col, Grid, H, Muted, Pop, Row, Screen, Segmented, Tabs, Tag } from '../../kit';
import { entries, entryId, entryKind, entryTitle } from '../../data/library';
import { Search, Thumb, useLibrary } from '../library/shell';
import { collections, Sidebar, useView } from '../library-r2/shell';
import { baseTabs, Inspector } from './shell';

export const title = 'Inspector + bulk';
export const idea = 'The pick with a Grid / List switch and checkboxes. One item selected: the tabbed inspector. Several ticked: the inspector turns into a bulk panel with the same tab strip (Actions, Collections).';

export default function Variant() {
  const lib = useLibrary();
  const v = useView();
  const [tab, setTab] = useState('Preview');
  const [bulkTab, setBulkTab] = useState('Actions');
  const [mode, setMode] = useState('Grid');
  const [checked, setChecked] = useState<string[]>([]);
  const list = lib.list.filter(v.test);
  const toggle = (id: string) => setChecked(c => c.includes(id) ? c.filter(x => x !== id) : [...c, id]);
  const box = (id: string) => <span onClick={ev => { ev.stopPropagation(); toggle(id); }}><Check label="" on={checked.includes(id)}/></span>;
  const picked = entries.filter(e => checked.includes(entryId(e)));
  return <Screen>
    <Box grow style={{ margin: 24 }}>
      <Row center gap={6}><H>Library</H><Search lib={lib}/><Pop label="+ Add ▾" right>{['New song', 'Import files…', 'Import OpenLyrics…', 'New collection'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop><Btn>✕</Btn></Row>
      <Row grow gap={10}>
        <Sidebar v={v} w={190}/>
        <Col grow gap={6}>
          <Row center gap={6}><b className="wf-grow">{v.view}</b><Muted>{list.length} items, tick to select many</Muted><Segmented options={['Grid', 'List']} value={mode} onChange={setMode}/></Row>
          <Col grow scroll gap={0}>
            {mode === 'Grid'
              ? <Grid cols={3} gap={12}>{list.map(e => <Col key={entryId(e)} gap={2}>
                  <Thumb entry={e} tally={(lib.selected === entryId(e) || checked.includes(entryId(e))) && 'sel'} onClick={() => lib.pick(e)}/>
                  <Row center gap={4}>{box(entryId(e))}<b className="wf-grow">{entryTitle(e)}</b><Muted>{entryKind(e)}</Muted></Row>
                </Col>)}</Grid>
              : list.map(e => <div key={entryId(e)} className={`wf-list-item${lib.selected === entryId(e) ? ' is-sel' : ''}`} onClick={() => lib.pick(e)}>
                  {box(entryId(e))}<b className="wf-grow">{entryTitle(e)}</b><Tag>{entryKind(e)}</Tag><Muted>{e.type === 'song' ? e.song.order.join(' ') : e.media.length ?? e.media.file}</Muted>
                </div>)}
          </Col>
        </Col>
        {picked.length > 1
          ? <Col w={400} gap={8} style={{ borderLeft: '1.5px solid #111', paddingLeft: 10 }}>
              <Row center><H>{picked.length} selected</H><span className="wf-grow"/><Btn small onClick={() => setChecked([])}>Clear</Btn></Row>
              <Tabs tabs={['Actions', 'Collections']} active={bulkTab} onChange={setBulkTab}/>
              <Col grow gap={6}>
                {bulkTab === 'Actions'
                  ? <><Muted>{picked.map(entryTitle).join(', ')}</Muted><Btn>+ Add all to service, in this order</Btn><Btn>Export as OpenLyrics…</Btn><Btn>Delete {picked.length} items…</Btn></>
                  : <>{collections.map(c => <Row key={c} center gap={4}><span className="wf-grow">▪ {c}</span><Btn small>Add all</Btn><Btn small>Remove all</Btn></Row>)}</>}
              </Col>
            </Col>
          : lib.current && <Inspector entry={lib.current} pages={baseTabs(lib.current)} tab={tab} setTab={setTab} onClose={() => lib.setSelected(null)}/>}
      </Row>
    </Box>
  </Screen>;
}
