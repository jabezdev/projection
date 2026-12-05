import { Box, Btn, Col, Field, Grid, H, Kbd, Muted, Pop, Row, Screen, Spacer, Tag } from '../../kit';
import { entryId, entryKind, entryTitle, type Entry } from '../../data/library';
import { Facts, Thumb, Tile, useLibrary } from '../library/shell';
import { Sidebar, useView } from './shell';

export const title = 'Search in the sidebar';
export const idea = 'Search moves to the top of the sidebar and scopes to the list you are in. While you type, the grid turns into results grouped by type with the matching lyric line. Details drop to a strip under the grid so tiles get the full width.';

function hit(e: Entry, q: string) {
  if (e.type !== 'song') return e.media.file;
  const line = e.song.parts.flatMap(p => p.lyrics.split('\n').map(l => `${p.code}: ${l}`)).find(l => l.toLowerCase().includes(q.toLowerCase()));
  return line ? `“${line}”` : e.song.order.join(' ');
}

export default function Variant() {
  const lib = useLibrary();
  const v = useView();
  const list = lib.list.filter(v.test);
  const searching = lib.query.trim().length > 0;
  const groups = (['Song', 'Video', 'Image', 'Audio'] as const).map(k => [k, list.filter(e => entryKind(e) === k)] as const).filter(([, l]) => l.length);
  return <Screen>
    <Box grow style={{ margin: 24 }}>
      <Row center gap={6}>
        <H>Library</H><Spacer/>
        <Btn>+ New song</Btn><Btn>Import files…</Btn><Btn>Import OpenLyrics…</Btn><Btn>✕</Btn>
      </Row>
      <Row grow gap={10}>
        <Col w={230} gap={6}>
          <Field placeholder={`Search ${v.view === 'All' ? 'everything' : v.view}…`} value={lib.query} onChange={lib.setQuery}/>
          <Row gap={4}><Muted>Try “rise”. Enter adds the top result.</Muted></Row>
          <Sidebar v={v} w={230}/>
        </Col>
        <Col grow gap={8}>
          <Row center gap={6}><b className="wf-grow">{searching ? `Results in ${v.view}` : v.view}</b>{searching && <Btn small onClick={() => v.setView('All')}>Search everything</Btn>}</Row>
          <Col grow scroll gap={8}>
            {searching
              ? groups.map(([kind, l]) => <Col key={kind} gap={0}>
                  <Muted>{kind.toUpperCase()}S</Muted>
                  {l.map((e, i) => <div key={entryId(e)} className={`wf-list-item${lib.selected === entryId(e) ? ' is-sel' : ''}`} onClick={() => lib.pick(e)}>
                    <Tag>{kind}</Tag><b>{entryTitle(e)}</b><span className="wf-grow wf-muted">{hit(e, lib.query)}</span>{i === 0 && kind === groups[0][0] && <Kbd>↵ add</Kbd>}
                  </div>)}
                </Col>)
              : <Grid cols={5} gap={12}>{list.map(e => <Tile key={entryId(e)} lib={lib} entry={e}/>)}</Grid>}
          </Col>
          {lib.current && <Row gap={10} h={150} style={{ borderTop: '1.5px solid #111', paddingTop: 8 }}>
            <Col w={230}><Thumb entry={lib.current}/></Col>
            <Col grow><Facts entry={lib.current}/></Col>
            <Col w={170} gap={4}>
              <Btn>+ Add to service</Btn>{lib.current.type === 'song' && <Btn>Edit song</Btn>}
              <Pop label="More ▾" up right>{['Rename', 'Add to collection…', 'Duplicate', 'Delete'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop>
            </Col>
          </Row>}
        </Col>
      </Row>
    </Box>
  </Screen>;
}
