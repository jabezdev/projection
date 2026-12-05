import { useState, type ReactNode } from 'react';
import { Box, Btn, Col, Field, Grid, H, Muted, Pop, Row, Screen, Segmented, Tag, Toggle } from '../../kit';
import { entryId, type Entry, type LibMedia, type LibSong } from '../../data/library';
import { Search, Tile, useLibrary } from '../library/shell';
import { Sidebar, useView } from '../library-r2/shell';
import { baseTabs, Inspector, Preview } from './shell';

export const title = 'Tabs follow the type';
export const idea = 'The inspector’s tabs change with what is selected. A song gets Slides, Arrangements, Graphics and Credits; a video or audio file gets Player and Playback defaults (start, end, loop, volume); an image gets Fit. Used in and Collections are always last.';

const songTabs = (s: LibSong): Record<string, ReactNode> => ({
  Arrangements: <Col gap={6}>{[['Full', s.order.join(' ')], ['Short', s.order.slice(0, 3).join(' ')]].map(([n, o]) => <div key={n} className="wf-list-item"><b>{n}</b><span className="wf-grow">{o}</span>{n === 'Full' && <Tag>default</Tag>}</div>)}<Btn small>+ New arrangement</Btn></Col>,
  Graphics: <Col gap={4}>{s.cues.length ? s.cues.map(c => <div key={c.label} className="wf-list-item">✦ <b>{c.label}</b><span className="wf-grow wf-muted">{c.part} slide {c.slide + 1}</span><Muted>{c.look}</Muted></div>) : <Muted>No graphics yet.</Muted>}<Btn small>Edit in song editor…</Btn></Col>,
  Credits: <Col gap={4}><Field label="Authors" value={s.authors}/><Grid cols={2} gap={4}><Field label="CCLI" value={s.ccli}/><Field label="Key" value={s.key}/></Grid><Field label="Copyright" value={s.copyright}/></Col>,
});

const playback = (m: LibMedia) => <Col gap={6}>
  <Muted>Defaults when this is added to a service. Each service can still change them.</Muted>
  <Grid cols={2} gap={4}><Field label="Start" value="0:00"/><Field label="End" value={m.length}/></Grid>
  <Toggle label="Loop" on={m.tags.includes('Background')}/><Toggle label="Show on confidence screen"/>
  <Row center gap={4}><Muted>Volume</Muted><Segmented options={['Mute', '50%', '80%', '100%']} value="80%" onChange={() => {}}/></Row>
  <Row center gap={4}><Muted>Speed</Muted><Segmented options={['0.5×', '1×', '2×']} value="1×" onChange={() => {}}/></Row>
</Col>;

function pagesFor(e: Entry): Record<string, ReactNode> {
  const base = baseTabs(e);
  const tail = { 'Used in': base['Used in'], Collections: base.Collections };
  if (e.type === 'song') return { Slides: <Preview entry={e}/>, ...songTabs(e.song), ...tail };
  const m = e.media;
  if (m.kind === 'Image') return { Preview: base.Preview, Fit: <Col gap={6}><Segmented options={['Fill', 'Fit', 'Stretch']} value="Fill" onChange={() => {}}/><Toggle label="Use as a background"/></Col>, Info: base.Info, ...tail };
  return { Player: base.Preview, Playback: playback(m), Info: base.Info, ...tail };
}

export default function Variant() {
  const lib = useLibrary();
  const v = useView();
  const [tab, setTab] = useState('Slides');
  const list = lib.list.filter(v.test);
  return <Screen>
    <Box grow style={{ margin: 24 }}>
      <Row center gap={6}><H>Library</H><Search lib={lib}/><Pop label="+ Add ▾" right>{['New song', 'Import files…', 'Import OpenLyrics…', 'New collection'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop><Btn>✕</Btn></Row>
      <Row grow gap={10}>
        <Sidebar v={v} w={190}/>
        <Col grow scroll gap={8}>
          <Row center><b className="wf-grow">{v.view}</b><Muted>{list.length} items, try a song, then a video</Muted></Row>
          <Grid cols={3} gap={12}>{list.map(x => <Tile key={entryId(x)} lib={lib} entry={x}/>)}</Grid>
        </Col>
        {lib.current && <Inspector entry={lib.current} pages={pagesFor(lib.current)} tab={tab} setTab={setTab} w={420} onClose={() => lib.setSelected(null)}/>}
      </Row>
    </Box>
  </Screen>;
}
