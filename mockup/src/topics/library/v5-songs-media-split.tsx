import { useState } from 'react';
import { Box, Btn, Col, Field, Grid, H, Img, List, Muted, Output, Pop, Row, Screen, Spacer, Tabs, Tag } from '../../kit';
import { media, songs, slidesOf, type MediaKind } from '../../data/library';

export const title = 'Songbook + media bin';
export const idea = 'Bold: songs and media become two different places. Songs is a songbook where picking a song opens its words for editing right there (no separate editor). Media is a bin you drop files into, grouped by kind.';

function Songbook() {
  const [id, setId] = useState('morning');
  const [q, setQ] = useState('');
  const list = songs.filter(s => `${s.title} ${s.parts.map(p => p.lyrics).join(' ')}`.toLowerCase().includes(q.toLowerCase()));
  const song = songs.find(s => s.id === id) ?? songs[0];
  return <Row grow gap={10}>
    <Col w={300} gap={6}>
      <Field placeholder="Search titles and lyrics…" value={q} onChange={setQ}/>
      <List items={list.map(s => <Col gap={0}><b>{s.title}</b><Muted>{s.key}, {s.order.join(' ')}, used {s.usedIn.length}×</Muted></Col>)} active={list.indexOf(song)} onPick={i => setId(list[i].id)}/>
      <Spacer/>
      <Row gap={4}><Btn grow>+ New song</Btn><Btn grow>Import OpenLyrics…</Btn></Row>
    </Col>
    <Col grow gap={6} style={{ borderLeft: '1.5px solid #111', paddingLeft: 10 }}>
      <Row center gap={6}><H>{song.title}</H><Tag>{song.key}</Tag><Spacer/><Btn small>↶</Btn><Btn small>↷</Btn><Btn>+ Add to service</Btn>
        <Pop label="⋯" right>{['Credits…', 'Graphics…', 'Where used', 'Duplicate', 'Delete'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop></Row>
      <Row center gap={2}><Muted>Order</Muted>{song.order.map((c, i) => <Btn key={i} small>{c}</Btn>)}<Btn small>+</Btn><Spacer/><Muted>Background</Muted><Btn small>{song.background} ▾</Btn></Row>
      <Row grow gap={10}>
        <Col grow scroll gap={6}>
          {song.parts.map(p => <Col key={p.code} gap={2}>
            <Row center gap={4}><Tag>{p.code}</Tag><b className="wf-grow">{p.name}</b><Muted>{slidesOf(p).length} slides</Muted></Row>
            <Field area={p.lyrics.split('\n').length} value={p.lyrics}/>
          </Col>)}
          <Row gap={2}>{['Verse', 'Chorus', 'Bridge', 'Tag', '…'].map(k => <Btn key={k} small>+ {k}</Btn>)}</Row>
        </Col>
        <Col w={280} gap={4}>
          <Output name="As projected">{song.parts[0].lyrics.split('\n\n')[0]}</Output>
          <Muted>{song.authors}, CCLI {song.ccli || '—'}</Muted>
          <Muted>Saves as you type. Undo steps back through saved edits.</Muted>
        </Col>
      </Row>
    </Col>
  </Row>;
}

function MediaBin() {
  const kinds: MediaKind[] = ['Video', 'Image', 'Audio'];
  return <Col grow gap={10} scroll>
    <Row center style={{ border: '2px dashed #111', padding: 18 }}><Col grow center gap={4}><b>Drop videos, images, audio or a PDF here</b><Row gap={4}><Btn small>Import files…</Btn><Btn small>Import folder…</Btn></Row></Col></Row>
    <Row center gap={6}><span className="wf-grow">1 file is missing (moved, or on another computer).</span><Btn small>Find them in a folder…</Btn></Row>
    {kinds.map(kind => <Col key={kind} gap={4}>
      <Row center><b className="wf-grow">{kind.toUpperCase()}</b><Muted>{media.filter(m => m.kind === kind).length}</Muted></Row>
      <Grid cols={6} gap={10}>{media.filter(m => m.kind === kind).map(m => <Col key={m.id} gap={2}>
        <Img label={m.missing ? 'MISSING' : m.length ?? kind}/>
        <Row center gap={2}><b className="wf-grow">{m.title}</b><Pop label="⋯" small right>{['Add to service', 'Use as background', 'Rename', 'Where used', 'Delete'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop></Row>
        {m.tags.includes('Background') && <Tag round>Background</Tag>}
      </Col>)}</Grid>
    </Col>)}
  </Col>;
}

export default function Variant() {
  const [tab, setTab] = useState('Songs');
  return <Screen>
    <Box grow style={{ margin: 24 }}>
      <Row center gap={6}><Tabs tabs={['Songs', 'Media']} active={tab} onChange={setTab}/><Spacer/><Btn>✕</Btn></Row>
      {tab === 'Songs' ? <Songbook/> : <MediaBin/>}
    </Box>
  </Screen>;
}
