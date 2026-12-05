import { useState } from 'react';
import { Box, Btn, Check, Col, Field, Grid, H, Img, Muted, Output, Pop, Row, Screen, Spacer, Tabs } from '../../kit';
import { entryId, entryUsedIn, slidesOf, type Entry } from '../../data/library';
import { Facts, Search, Tile, useLibrary } from '../library/shell';
import { collections, Sidebar, tagsOf, useView } from '../library-r2/shell';

export const title = 'Picked: inspector with tabs';
export const idea = 'The pick with a wider right inspector in tabs: Preview (every slide of a song, or a player for media), Info (rename, credits, file), Used in (services you can jump to) and Collections (tick boxes).';

function Preview({ entry }: { entry: Entry }) {
  if (entry.type === 'media') return <Col gap={4}><Img label={entry.media.missing ? 'MISSING FILE' : `${entry.media.kind} player`}/>{entry.media.kind !== 'Image' && <Row center gap={4}><Btn small>▶</Btn><div className="wf-grow" style={{ borderTop: '2px solid #111' }}/><Muted>{entry.media.length}</Muted></Row>}</Col>;
  return <Col gap={6}>{entry.song.order.map((code, i) => {
    const part = entry.song.parts.find(p => p.code === code)!;
    return <Row key={i} gap={6}><Muted>{code}</Muted><Grid cols={2} gap={4} style={{ flex: 1 }}>{slidesOf(part).map((t, j) => <Output key={j} name={`${code}/${j + 1}`}><span style={{ fontSize: 9, whiteSpace: 'pre-line' }}>{t}</span></Output>)}</Grid></Row>;
  })}</Col>;
}

function Info({ entry }: { entry: Entry }) {
  return <Col gap={6}>
    <Field label="Title" value={entry.type === 'song' ? entry.song.title : entry.media.title}/>
    <Facts entry={entry}/>
    {entry.type === 'media' && <Row gap={4}><Btn small>Show in folder</Btn><Btn small>Replace file…</Btn></Row>}
  </Col>;
}

function UsedIn({ entry }: { entry: Entry }) {
  const used = entryUsedIn(entry);
  return <Col gap={4}>{used.length ? used.map(s => <div key={s} className="wf-list-item"><span className="wf-grow">{s}</span><Btn small>Open ›</Btn></div>) : <Muted>Not used in any service yet.</Muted>}</Col>;
}

export default function Variant() {
  const lib = useLibrary();
  const v = useView();
  const [tab, setTab] = useState('Preview');
  const list = lib.list.filter(v.test);
  const e = lib.current;
  return <Screen>
    <Box grow style={{ margin: 24 }}>
      <Row center gap={6}>
        <H>Library</H><Search lib={lib}/>
        <Pop label="+ Add ▾" right>{['New song', 'Import files…', 'Import OpenLyrics…', 'New collection'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop><Btn>✕</Btn>
      </Row>
      <Row grow gap={10}>
        <Sidebar v={v} w={190}/>
        <Col grow scroll gap={8}>
          <Row center><b className="wf-grow">{v.view}</b><Muted>{list.length} items</Muted></Row>
          <Grid cols={3} gap={12}>{list.map(x => <Tile key={entryId(x)} lib={lib} entry={x}/>)}</Grid>
        </Col>
        {e && <Col w={400} gap={8} style={{ borderLeft: '1.5px solid #111', paddingLeft: 10 }}>
          <Row center><H>{e.type === 'song' ? e.song.title : e.media.title}</H><Spacer/><Btn small onClick={() => lib.setSelected(null)}>✕</Btn></Row>
          <Tabs tabs={['Preview', 'Info', 'Used in', 'Collections']} active={tab} onChange={setTab}/>
          <Col grow scroll>
            {tab === 'Preview' && <Preview entry={e}/>}
            {tab === 'Info' && <Info entry={e}/>}
            {tab === 'Used in' && <UsedIn entry={e}/>}
            {tab === 'Collections' && <Col gap={4}>{collections.map(c => <Check key={c} label={c} on={tagsOf(e).includes(c)}/>)}<Btn small>+ New collection</Btn></Col>}
          </Col>
          <Row gap={4}><Btn grow>+ Add to service</Btn>{e.type === 'song' && <Btn grow>Edit song</Btn>}<Pop label="⋯" up right>{['Duplicate', 'Delete'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop></Row>
        </Col>}
      </Row>
    </Box>
  </Screen>;
}
