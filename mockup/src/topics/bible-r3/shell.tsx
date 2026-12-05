import { useState, type ReactNode } from 'react';
import { Box, Btn, Col, Field, Grid, Muted, Output, Row, Screen, Segmented, Spacer, Toggle } from '../../kit';
import { books, parseRef, refLabel, searchText } from '../../data/bible';
import { Marked, isRef, useBible, type Bible } from '../bible-r2/shell';

export const looks = ['Scripture (default)', 'Clean white', 'Lower third', 'Big centered'];
export const backgrounds = ['From the look', 'Black', 'Blue motion loop', 'Sunday still'];

function Panes({ b, hits }: { b: Bible; hits: ReturnType<typeof searchText> }) {
  const count = (test: (h: (typeof hits)[number]) => boolean) => hits.filter(test).length;
  return <Row grow gap={10}>
    <Col w={196} gap={6} scroll>
      {[false, true].map(nt => <Col key={String(nt)} gap={3}>
        <Muted>{nt ? 'New Testament' : 'Old Testament'}</Muted>
        <Grid cols={4} gap={1}>{books.map((bk, i) => bk.nt === nt && <Btn key={bk.en} small on={b.view.book === i} title={`${bk.en} (${bk.tl})`} onClick={() => b.pickBook(i)}>{bk.short}{count(h => h.ref.book === i) ? <sup>{count(h => h.ref.book === i)}</sup> : null}</Btn>)}</Grid>
      </Col>)}
    </Col>
    <Col w={250} gap={4} scroll>
      <Muted>{books[b.view.book].en}</Muted>
      <Grid cols={6} gap={1}>{Array.from({ length: books[b.view.book].chapters }, (_, i) => {
        const n = count(h => h.ref.book === b.view.book && h.ref.chapter === i + 1);
        return <Btn key={i} small on={b.view.chapter === i + 1} onClick={() => b.pickChapter(i + 1)}>{i + 1}{n ? <sup>{n}</sup> : null}</Btn>;
      })}</Grid>
    </Col>
    <Col grow gap={4} scroll>
      <Row><Muted>{books[b.view.book].en} {b.view.chapter}</Muted><Spacer/><Muted>Drag to paint, start on a picked verse to erase</Muted></Row>
      <div className="wf-grid" style={{ gridTemplateColumns: 'repeat(8, minmax(0, 1fr))', gap: 1, userSelect: 'none' }}>
        {b.verses.map(v => {
          const hit = hits.some(h => h.ref.book === b.view.book && h.ref.chapter === b.view.chapter && h.ref.from === v);
          return <div key={v} onMouseDown={e => { e.preventDefault(); b.down(v, b.isPicked(v) ? 'remove' : 'add'); }} onMouseEnter={() => b.enter(v)}>
            <Btn small wide tally={b.isLive({ ...b.view, verse: v }) ? 'air' : b.isPicked(v) ? 'sel' : undefined}>{hit ? <u><b>{v}</b></u> : v}</Btn>
          </div>;
        })}
      </div>
    </Col>
    <Col w={320} gap={6}>
      <Row center><b className="wf-grow">{b.label || 'Nothing picked'}</b><Muted>{b.picks.length} slides</Muted></Row>
      <Toggle label="Screen follows the picks" on={b.follow} onChange={b.setFollow}/>
      <Col grow scroll gap={4}>{b.picks.map(p => <Box key={`${p.chapter}:${p.verse}`} flat tally={b.isLive(p) ? 'air' : undefined} onClick={() => b.onAir && b.follow && b.show(p)} style={{ padding: 4 }}>
        <div onDoubleClick={() => b.show(p)}><Output name={`${books[p.book].en} ${p.chapter}:${p.verse}${b.isLive(p) ? ' ON AIR' : ''}`}>
          <Row gap={6} style={{ fontSize: 10, padding: 6 }}><span style={{ flex: 1 }}>{b.text(p)}</span>{b.parallel && <span style={{ flex: 1 }}>{b.text(p, b.second)}</span>}</Row>
        </Output></div>
      </Box>)}</Col>
    </Col>
  </Row>;
}

export function Frame({ bar }: { bar: (b: Bible) => ReactNode }) {
  const b = useBible();
  const [query, setQuery] = useState('');
  const hits = query && !isRef(query) ? searchText(query) : [];
  const type = (q: string) => { setQuery(q); const r = parseRef(q); if (r) b.go(r); };
  return <Screen>
    <Box grow style={{ margin: 16 }} title="Bible" actions={<Btn small>✕</Btn>}>
      <Row gap={6} center>
        <Field grow placeholder="Reference or words: “new every morning”" value={query} onChange={type}/>
        <Segmented options={['KJV', 'ADB']} value={b.translation} onChange={b.setTranslation}/>
        <Toggle label={`+ ${b.second} side by side`} on={b.parallel} onChange={b.setParallel}/>
        {b.picks.length > 0 && <Btn small onClick={b.clear}>Clear picks</Btn>}
      </Row>
      {hits.length > 0 && <Row gap={4} wrap center>
        <Muted>{hits.length} found:</Muted>
        {hits.slice(0, 6).map((h, i) => <Btn key={i} small title={h.text} onClick={() => b.jump(h.ref)}>{refLabel(h.ref)}</Btn>)}
        <Muted><Marked text={hits[0].text} query={query}/></Muted>
      </Row>}
      <Panes b={b} hits={hits}/>
      {bar(b)}
    </Box>
  </Screen>;
}
