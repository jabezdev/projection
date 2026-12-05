import { useState } from 'react';
import { Box, Btn, Col, Grid, H, Muted, Pop, Row, Screen, Spacer } from '../../kit';
import { entryId, entryTitle, entryUsedIn } from '../../data/library';
import { Search, Tile, useLibrary } from '../library/shell';
import { Sidebar, useView } from '../library-r2/shell';
import { baseTabs, Inspector, Preview } from './shell';

export const title = 'Inspector opens big';
export const idea = 'The inspector is a narrow column for a quick look. ⤢ (or double-click a tile) widens it over the grid so the slides, the player and the “Used in” list get room; the sidebar stays, so you can keep browsing from it.';

export default function Variant() {
  const lib = useLibrary();
  const v = useView();
  const [tab, setTab] = useState('Preview');
  const [big, setBig] = useState(false);
  const list = lib.list.filter(v.test);
  const e = lib.current;
  const pages = e && { ...baseTabs(e), Preview: <Preview entry={e} cols={big ? 4 : 1}/>, 'Used in': big ? <Col gap={0}>{['Date', ...entryUsedIn(e)].map((s, i) => <div key={s} className="wf-list-item">{i === 0 ? <><b className="wf-grow">Service</b><b>Arrangement</b></> : <><span className="wf-grow">{s}</span><Muted>V1 C V2 C B C</Muted><Btn small>Open ›</Btn></>}</div>)}</Col> : baseTabs(e)['Used in'] };
  return <Screen>
    <Box grow style={{ margin: 24 }}>
      <Row center gap={6}><H>Library</H><Search lib={lib}/><Pop label="+ Add ▾" right>{['New song', 'Import files…', 'Import OpenLyrics…', 'New collection'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop><Btn>✕</Btn></Row>
      <Row grow gap={10}>
        <Sidebar v={v} w={190}/>
        {!(big && e) && <Col grow scroll gap={8}>
          <Row center><b className="wf-grow">{v.view}</b><Muted>{list.length} items, double-click to open big</Muted></Row>
          <Grid cols={4} gap={12}>{list.map(x => <div key={entryId(x)} onDoubleClick={() => { lib.pick(x); setBig(true); }}><Tile lib={lib} entry={x}/></div>)}</Grid>
        </Col>}
        {e && pages && <Inspector entry={e} pages={pages} tab={tab} setTab={setTab} w={320} grow={big} onClose={() => { lib.setSelected(null); setBig(false); }}
          head={<><Btn small onClick={() => setBig(!big)}>{big ? '⤡ Back to grid' : '⤢ Open big'}</Btn>{big && <><Spacer/><Btn small>‹ Prev</Btn><Btn small>Next ›</Btn></>}</>}/>}
      </Row>
      {big && e && <Muted>Browsing “{v.view}”: ‹ Prev and Next › step through it without leaving the big view. {entryTitle(e)} is selected.</Muted>}
    </Box>
  </Screen>;
}
