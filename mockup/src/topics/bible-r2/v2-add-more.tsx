import { useState } from 'react';
import { Box, Btn, Check, Col, Field, Muted, Row, Screen, Segmented, Tag } from '../../kit';
import { books, parseRef, refLabel, searchText, type Hit } from '../../data/bible';
import { BookPane, BottomBar, ChapterPane, Marked, SlidesPane, VerseGrid, isRef, useBible } from './shell';

export const title = 'Chips and + Add more';
export const idea = 'No keys to remember. What you picked shows as chips (✕ removes one). Press + Add more and the next drag adds to the list, even from another chapter. Typing words swaps the chapter and verse panes for a full results list you can tick, grouped by book.';

export default function Variant() {
  const b = useBible();
  const [adding, setAdding] = useState(false);
  const [query, setQuery] = useState('');
  const [scope, setScope] = useState('All');
  const words = query && !isRef(query);
  const hits = words ? searchText(query, scope === 'Old' ? 'ot' : scope === 'New' ? 'nt' : 'all') : [];
  const ticked = (h: Hit) => b.picks.some(p => p.book === h.ref.book && p.chapter === h.ref.chapter && p.verse === h.ref.from);
  const type = (q: string) => { setQuery(q); const r = parseRef(q); if (r) b.go(r, adding); };
  return <Screen>
    <Box grow style={{ margin: 16 }} title="Bible" actions={<Btn small>✕</Btn>}>
      <Field placeholder="Reference, or words from the verse (“all things work together”)" value={query} onChange={type}/>
      <Row center gap={4} wrap>
        <Muted>Picked:</Muted>
        {b.runs.flatMap(g => g.runs.map(([a, z]) => <Btn key={g.ch + a} small on onClick={() => { for (let v = a; v <= z; v++) b.toggle({ book: books.findIndex(x => g.ch.startsWith(x.en)), chapter: Number(g.ch.split(' ').at(-1)), verse: v }); }}>{g.ch}:{a === z ? a : `${a}–${z}`} ✕</Btn>))}
        <Btn small tally={adding ? 'sel' : undefined} onClick={() => setAdding(!adding)}>{adding ? 'Adding… (done)' : '+ Add more'}</Btn>
        {b.picks.length > 0 && <Btn small onClick={b.clear}>Clear</Btn>}
      </Row>
      <Row grow gap={10}>
        <BookPane b={b}/>
        {words ? <Col grow gap={6} scroll>
          <Row center gap={6}><b>{hits.length} verses have these words</b><Segmented options={['All', 'Old', 'New']} value={scope} onChange={setScope}/><Btn small onClick={() => setQuery('')}>Back to the grid</Btn></Row>
          {hits.map((h, i) => <Row key={i} gap={8} center className="wf-list-item">
            <Check label="" on={ticked(h)} onChange={() => b.toggle({ book: h.ref.book, chapter: h.ref.chapter, verse: h.ref.from })}/>
            <b style={{ width: 120 }} onClick={() => { b.jump(h.ref); setQuery(''); }}>{refLabel(h.ref)}</b>
            <span className="wf-grow"><Marked text={h.text} query={query}/></span><Tag>{h.translation}</Tag>
          </Row>)}
          <Muted>Tick to add, click a reference to open its chapter</Muted>
        </Col> : <>
          <ChapterPane b={b}/>
          <VerseGrid b={b} mode={() => adding ? 'add' : 'replace'} hint={adding ? 'Drag adds to the list' : 'Drag to pick'}/>
        </>}
        <SlidesPane b={b}/>
      </Row>
      <BottomBar b={b}/>
    </Box>
  </Screen>;
}
