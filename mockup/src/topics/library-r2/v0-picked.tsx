import { useState } from 'react';
import { Box, Btn, Col, Grid, H, List, Muted, Pop, Row, Screen } from '../../kit';
import { entries, entryId, media, songs, type Entry } from '../../data/library';
import { Details, Search, Tile, useLibrary } from '../library/shell';

export const title = 'Picked: sidebar';
export const idea = 'A file-manager layout: a left sidebar with types, smart lists (Recently used, Not used in 6 months, Missing files) and your own collections, a grid in the middle and details on the right.';

const smart: [string, (e: Entry) => boolean][] = [
  ['All', () => true],
  ['Songs', e => e.type === 'song'],
  ['Videos', e => e.type === 'media' && e.media.kind === 'Video'],
  ['Images', e => e.type === 'media' && e.media.kind === 'Image'],
  ['Audio', e => e.type === 'media' && e.media.kind === 'Audio'],
  ['Recently used', e => e.type === 'song' ? e.song.usedIn.length > 0 : e.media.usedIn.length > 0],
  ['Not used in 6 months', e => e.type === 'song' && (e.song.lastUsed === 'Never' || e.song.lastUsed === '2 Mar')],
  ['Missing files', e => e.type === 'media' && !!e.media.missing],
];
const collections = ['Background', 'Countdown', 'Praise', 'Worship', 'Pads'];
const tagged = (tag: string) => (e: Entry) => (e.type === 'song' ? e.song.tags : e.media.tags).includes(tag);

export default function Variant() {
  const lib = useLibrary();
  const [view, setView] = useState('All');
  const test = smart.find(([n]) => n === view)?.[1] ?? tagged(view);
  const list = lib.list.filter(test);
  const n = (t: (e: Entry) => boolean) => <Muted>{entries.filter(t).length}</Muted>;
  return <Screen>
    <Box grow style={{ margin: 24 }}>
      <Row center gap={6}>
        <H>Library</H><Search lib={lib}/>
        <Pop label="+ Add ▾" right>{['New song', 'Import files…', 'Import OpenLyrics…', 'New collection'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop>
        <Btn>✕</Btn>
      </Row>
      <Row grow gap={10}>
        <Col w={210} gap={6} scroll>
          <Muted>LIBRARY</Muted>
          <List items={smart.slice(0, 5).map(([name, t]) => <><span className="wf-grow">{name}</span>{n(t)}</>)} active={smart.slice(0, 5).findIndex(([x]) => x === view)} onPick={i => setView(smart[i][0])}/>
          <Muted>SMART LISTS</Muted>
          <List items={smart.slice(5).map(([name, t]) => <><span className="wf-grow">{name}</span>{n(t)}</>)} active={smart.slice(5).findIndex(([x]) => x === view)} onPick={i => setView(smart[i + 5][0])}/>
          <Muted>COLLECTIONS</Muted>
          <List items={collections.map(c => <><span className="wf-grow">▪ {c}</span>{n(tagged(c))}</>)} active={collections.indexOf(view)} onPick={i => setView(collections[i])}/>
          <Btn small>+ New collection</Btn>
          <Muted>Drag tiles onto a collection to file them.</Muted>
        </Col>
        <Col grow scroll gap={8}>
          <Row center gap={6}><b className="wf-grow">{view}</b><Muted>{songs.length} songs, {media.length} media</Muted><Btn small>Grid</Btn><Btn small>List</Btn></Row>
          {view === 'Missing files' && <Row center gap={6}><span className="wf-grow">These files moved or live on another computer.</span><Btn small>Find them in a folder…</Btn></Row>}
          <Grid cols={4} gap={12}>{list.map(e => <Tile key={entryId(e)} lib={lib} entry={e}/>)}</Grid>
        </Col>
        {lib.current && <Details entry={lib.current} w={280}/>}
      </Row>
    </Box>
  </Screen>;
}
