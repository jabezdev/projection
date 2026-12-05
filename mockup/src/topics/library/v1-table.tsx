import { useState } from 'react';
import { Box, Btn, Check, Col, Grid, H, Muted, Pop, Row, Screen, Spacer, Tag } from '../../kit';
import { entryId, entryKind, entryTitle, entryUsedIn, type Entry } from '../../data/library';
import { Facts, FilterChips, ImportButtons, MissingBanner, Search, Thumb, useLibrary } from './shell';

export const title = 'Dense table';
export const idea = 'A sortable table instead of tiles: arrangement, key, CCLI, last used and uses in columns, checkboxes for bulk add, tag or delete, and a short details strip at the bottom.';

const cols = '28px 2fr 80px 1.4fr 50px 90px 80px 60px 32px';
const head = ['', 'Title ▾', 'Type', 'Arrangement / length', 'Key', 'CCLI', 'Last used', 'Uses', ''];

function cells(e: Entry) {
  if (e.type === 'song') return [e.song.order.join(' '), e.song.key, e.song.ccli || '—', e.song.lastUsed];
  return [e.media.missing ? 'MISSING FILE' : e.media.length ?? e.media.file, '', '', ''];
}

export default function Variant() {
  const lib = useLibrary();
  const [checked, setChecked] = useState<string[]>([]);
  const toggle = (id: string) => setChecked(c => c.includes(id) ? c.filter(x => x !== id) : [...c, id]);
  return <Screen>
    <Box grow style={{ margin: 24 }}>
      <Row center gap={6}><H>Library</H><Search lib={lib}/><ImportButtons/><Btn>✕</Btn></Row>
      <Row center gap={6}><FilterChips lib={lib}/><Spacer/><Muted>{lib.list.length} shown</Muted></Row>
      <MissingBanner/>
      {checked.length > 0 && <Row center gap={4} style={{ border: '1.5px solid #111', padding: 4 }}>
        <b>{checked.length} selected</b><Btn small>+ Add all to service</Btn><Btn small>Add tag…</Btn><Btn small>Export OpenLyrics…</Btn><Btn small>Delete…</Btn><Spacer/><Btn small onClick={() => setChecked([])}>Clear</Btn>
      </Row>}
      <Col grow scroll gap={0}>
        <Grid cols={cols} gap={6} style={{ borderBottom: '1.5px solid #111', padding: '2px 4px' }}>{head.map((h, i) => <b key={i} className="wf-muted">{h}</b>)}</Grid>
        {lib.list.map(e => {
          const id = entryId(e);
          return <div key={id} className={`wf-list-item${lib.selected === id ? ' is-sel' : ''}`} onClick={() => lib.setSelected(id)} onDoubleClick={() => {}} style={{ display: 'grid', gridTemplateColumns: cols, gap: 6 }}>
            <span onClick={ev => { ev.stopPropagation(); toggle(id); }}><Check label="" on={checked.includes(id)}/></span>
            <b>{entryTitle(e)}</b><Tag>{entryKind(e)}</Tag>
            {cells(e).map((c, i) => <span key={i}>{c}</span>)}
            <span>{entryUsedIn(e).length}</span>
            <Pop label="⋯" small right>{['Add to service', 'Edit', 'Rename', 'Show where used', 'Delete'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop>
          </div>;
        })}
      </Col>
      {lib.current && <Row gap={10} h={170} style={{ borderTop: '1.5px solid #111', paddingTop: 8 }}>
        <Col w={260}><Thumb entry={lib.current}/></Col>
        <Col grow><Facts entry={lib.current}/></Col>
        <Col w={180} gap={4}><Btn>+ Add to service</Btn>{lib.current.type === 'song' && <Btn>Edit library song</Btn>}<Btn>Delete</Btn></Col>
      </Row>}
    </Box>
  </Screen>;
}
