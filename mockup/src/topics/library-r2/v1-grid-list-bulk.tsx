import { useState } from 'react';
import { Box, Btn, Check, Col, Grid, H, Muted, Pop, Row, Screen, Segmented, Spacer, Tag } from '../../kit';
import { entryId, entryKind, entryTitle, entryUsedIn, type Entry } from '../../data/library';
import { Details, Search, Thumb, useLibrary } from '../library/shell';
import { collections, Sidebar, tagsOf, useView } from './shell';

export const title = 'Grid or list, bulk edits';
export const idea = 'The pick, plus a Grid / List switch (list = the dense table) and checkboxes on every item, so you can file, add or delete many at once from a bar that appears over the grid.';

const cols = '24px 2fr 70px 1.4fr 50px 80px 1fr';

export default function Variant() {
  const lib = useLibrary();
  const v = useView();
  const [mode, setMode] = useState('Grid');
  const [checked, setChecked] = useState<string[]>(['river', 'great']);
  const list = lib.list.filter(v.test);
  const toggle = (id: string) => setChecked(c => c.includes(id) ? c.filter(x => x !== id) : [...c, id]);
  const box = (e: Entry) => <span onClick={ev => { ev.stopPropagation(); toggle(entryId(e)); }}><Check label="" on={checked.includes(entryId(e))}/></span>;
  return <Screen>
    <Box grow style={{ margin: 24 }}>
      <Row center gap={6}>
        <H>Library</H><Search lib={lib}/>
        <Pop label="+ Add ▾" right>{['New song', 'Import files…', 'Import OpenLyrics…', 'New collection'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop><Btn>✕</Btn>
      </Row>
      <Row grow gap={10}>
        <Sidebar v={v}/>
        <Col grow gap={6}>
          <Row center gap={6}><b className="wf-grow">{v.view}</b><Muted>{list.length} items</Muted><Segmented options={['Grid', 'List']} value={mode} onChange={setMode}/></Row>
          {checked.length > 0 && <Row center gap={4} style={{ border: '2px solid #111', padding: 4 }}>
            <b>{checked.length} selected</b><Btn small>+ Add to service</Btn>
            <Pop label="Add to collection ▾" small>{collections.map(c => <Btn key={c} small wide>▪ {c}</Btn>)}<Btn small wide>+ New collection…</Btn></Pop>
            <Btn small>Remove from “{v.view}”</Btn><Btn small>Delete…</Btn><Spacer/><Btn small onClick={() => setChecked([])}>Clear</Btn>
          </Row>}
          <Col grow scroll gap={0}>
            {mode === 'Grid'
              ? <Grid cols={4} gap={12}>{list.map(e => <Col key={entryId(e)} gap={2}>
                  <Thumb entry={e} tally={lib.selected === entryId(e) && 'sel'} onClick={() => lib.pick(e)}/>
                  <Row center gap={4}>{box(e)}<b className="wf-grow">{entryTitle(e)}</b></Row>
                  <Muted>{e.type === 'song' ? `Song (${e.song.order.join(' ')})` : e.media.kind}</Muted>
                </Col>)}</Grid>
              : <>
                <Grid cols={cols} gap={6} style={{ borderBottom: '1.5px solid #111', padding: '2px 8px' }}>{['', 'Title ▾', 'Type', 'Arrangement / length', 'Key', 'Last used', 'Collections'].map((h, i) => <b key={i} className="wf-muted">{h}</b>)}</Grid>
                {list.map(e => <div key={entryId(e)} className={`wf-list-item${lib.selected === entryId(e) ? ' is-sel' : ''}`} onClick={() => lib.pick(e)} style={{ display: 'grid', gridTemplateColumns: cols, gap: 6 }}>
                  {box(e)}<b>{entryTitle(e)}</b><Tag>{entryKind(e)}</Tag>
                  <span>{e.type === 'song' ? e.song.order.join(' ') : e.media.missing ? 'MISSING' : e.media.length ?? e.media.file}</span>
                  <span>{e.type === 'song' ? e.song.key : ''}</span><span>{e.type === 'song' ? e.song.lastUsed : entryUsedIn(e).length ? 'Used' : '—'}</span>
                  <Muted>{tagsOf(e).join(', ')}</Muted>
                </div>)}
              </>}
          </Col>
        </Col>
        {lib.current && <Details entry={lib.current} w={270}/>}
      </Row>
    </Box>
  </Screen>;
}
