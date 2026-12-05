import { useState } from 'react';
import { Btn, Col, Field, Kbd, Muted, Output, Row, Screen, Spacer, Tag } from '../../kit';
import { entryId, entryKind, entryTitle, filters, matches, type Entry, type Filter } from '../../data/library';
import { Facts, Thumb, useLibrary } from './shell';

export const title = 'Search first';
export const idea = 'The library is one big search box, like a command palette: results grouped by type with the matching lyric line shown, arrow keys to move, Enter adds to the service and E edits. Import and new song sit at the foot.';

function snippet(e: Entry, q: string) {
  if (e.type !== 'song' || !q.trim()) return e.type === 'song' ? e.song.order.join(' ') : e.media.file;
  const line = e.song.parts.flatMap(p => p.lyrics.split('\n').map(l => `${p.code}: ${l}`)).find(l => l.toLowerCase().includes(q.trim().toLowerCase()));
  return line ? `“${line}”` : e.song.order.join(' ');
}

export default function Variant() {
  const lib = useLibrary();
  const [scope, setScope] = useState<Filter>('All');
  const groups = (['Song', 'Video', 'Image', 'Audio'] as const).map(kind => [kind, lib.list.filter(e => entryKind(e) === kind && matches(e, scope))] as const).filter(([, l]) => l.length);
  return <Screen>
    <Col grow center style={{ padding: 40 }}>
      <Col w={980} grow gap={8} style={{ border: '2px solid #111', padding: 14, boxShadow: '6px 6px 0 #111' }}>
        <Row center gap={6}><Field grow placeholder="Type a title, a lyric line or a file name…" value={lib.query} onChange={lib.setQuery}/><Kbd>Ctrl+L</Kbd></Row>
        <Row gap={2}>{filters.map(f => <Btn key={f} small on={scope === f} onClick={() => setScope(f)}>{f}</Btn>)}<Spacer/><Muted>Tab cycles type</Muted></Row>
        <Row grow gap={12}>
          <Col grow scroll gap={8}>
            {groups.map(([kind, list]) => <Col key={kind} gap={0}>
              <Muted>{kind.toUpperCase()}S</Muted>
              {list.map(e => <div key={entryId(e)} className={`wf-list-item${lib.selected === entryId(e) ? ' is-sel' : ''}`} onClick={() => lib.pick(e)}>
                <Tag>{entryKind(e)}</Tag><b>{entryTitle(e)}</b><span className="wf-grow wf-muted">{snippet(e, lib.query)}</span>
                {lib.selected === entryId(e) && <><Kbd>↵ add</Kbd>{e.type === 'song' && <Kbd>E edit</Kbd>}</>}
              </div>)}
            </Col>)}
            {!groups.length && <Col gap={6}><Muted>No match for “{lib.query}”.</Muted><Btn>+ New song “{lib.query}”</Btn></Col>}
          </Col>
          {lib.current && <Col w={320} gap={8}>
            {lib.current.type === 'song' ? <Output name="Preview">{lib.current.song.parts[0].lyrics.split('\n\n')[0]}</Output> : <Thumb entry={lib.current}/>}
            <Facts entry={lib.current}/>
            <Spacer/>
            <Row gap={4}><Btn grow>+ Add <Kbd>↵</Kbd></Btn><Btn grow>Add after on air</Btn></Row>
            <Row gap={4}>{lib.current.type === 'song' && <Btn grow>Edit <Kbd>E</Kbd></Btn>}<Btn grow>Rename</Btn><Btn grow>Delete</Btn></Row>
          </Col>}
        </Row>
        <Row center gap={6} style={{ borderTop: '1.5px solid #111', paddingTop: 6 }}>
          <Btn small>+ New song</Btn><Btn small>Import files…</Btn><Btn small>Import OpenLyrics…</Btn><Spacer/>
          <Muted>1 file missing</Muted><Btn small>Relink…</Btn><Btn small>Browse all ▸</Btn>
        </Row>
      </Col>
    </Col>
  </Screen>;
}
