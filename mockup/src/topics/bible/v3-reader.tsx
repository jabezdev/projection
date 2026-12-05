import { useState } from 'react';
import { Box, Btn, Col, Field, Muted, Row, Screen, Spacer } from '../../kit';
import { books } from '../../data/bible';
import { Actions, Versions, inRange, text, useBible, useKeepInView } from './shell';

export const title = 'Read the chapter';
export const idea = 'Feels like opening a Bible: a book list on the left, chapter numbers across the top, and the whole chapter as readable text. Click a verse to select it, drag or shift-click to grow the range. A small bar floats on the selection with Show now and Add.';

export default function Variant() {
  const b = useBible();
  const keep = useKeepInView(b);
  const [filter, setFilter] = useState('');
  const [nt, setNt] = useState(true);
  const r = b.ref!;
  const list = books.map((bk, i) => ({ bk, i })).filter(({ bk }) => filter ? bk.en.toLowerCase().includes(filter.toLowerCase()) || bk.tl.toLowerCase().includes(filter.toLowerCase()) : bk.nt === nt);
  return <Screen>
    <Box grow style={{ margin: 16 }} title="Bible" actions={<Row gap={8}><Versions b={b}/><Btn small>✕</Btn></Row>}>
      <Row grow gap={0}>
        <Col w={190} gap={4} style={{ borderRight: '1px solid #000', paddingRight: 8 }}>
          <Field placeholder="Find a book or type jn 3:16" value={filter} onChange={q => { setFilter(q); b.typed(q); }}/>
          <Row gap={0}><Btn small grow on={!nt} onClick={() => setNt(false)}>Old</Btn><Btn small grow on={nt} onClick={() => setNt(true)}>New</Btn></Row>
          <Col grow scroll gap={0}>{list.map(({ bk, i }) => <div key={bk.en} className={`wf-list-item${r.book === i ? ' is-sel' : ''}`} onClick={() => b.pickBook(i)}>{bk.en}<Spacer/><Muted>{bk.tl !== bk.en ? bk.tl : ''}</Muted></div>)}</Col>
        </Col>
        <Col grow gap={8} style={{ paddingLeft: 12 }}>
          <Row gap={2} wrap>
            <b style={{ marginRight: 8, fontSize: 18 }}>{books[r.book].en}</b>
            {Array.from({ length: books[r.book].chapters }, (_, i) => <Btn key={i} small on={r.chapter === i + 1} onClick={() => b.pickChapter(i + 1)}>{i + 1}</Btn>)}
          </Row>
          <Col grow scroll gap={0} style={{ fontSize: 15, lineHeight: 1.6, maxWidth: b.parallel ? undefined : 720 }}>
            {b.verses.map(v => <div key={v} ref={v === r.from ? keep : undefined} style={{ position: 'relative' }}>
              <Row gap={14} style={{ padding: '2px 8px', cursor: 'pointer', ...(inRange(b, v) && { background: '#ddd' }) }}>
                <span onClick={e => b.pickVerse(v, e.shiftKey)} style={{ flex: 1 }}><sup><b>{v}</b></sup> {text(b, v)}</span>
                {b.parallel && <span style={{ flex: 1 }} className="wf-muted"><sup>{v}</sup> {text(b, v, b.second)}</span>}
              </Row>
              {v === r.to && <Row gap={4} style={{ position: 'absolute', right: 8, bottom: -30, zIndex: 2, background: '#fff', border: '2px solid #000', padding: 4 }}>
                <b style={{ padding: '0 6px' }}>{b.label}</b><Btn small onClick={b.add}>Add</Btn><Btn small tally="next" onClick={() => b.show()}>Show now</Btn>
              </Row>}
            </div>)}
          </Col>
        </Col>
      </Row>
      <Actions b={b}/>
    </Box>
  </Screen>;
}
