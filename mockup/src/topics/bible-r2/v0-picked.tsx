import { useState } from 'react';
import { Box, Btn, Col, Field, Grid, Muted, Row, Screen } from '../../kit';
import { books } from '../../data/bible';
import { Actions, Hints, Slides, Versions, useBible } from '../bible/shell';

export const title = 'Pick, don’t type';
export const idea = 'Book, chapter and verse are buttons you click in three panes, left to right. Click a verse to start, shift-click (or click a second one) to end the range. The box on top still takes typing and lights up the same buttons.';

export default function Variant() {
  const b = useBible();
  const [query, setQuery] = useState('');
  const [anchor, setAnchor] = useState(true);
  const r = b.ref;
  const verse = (v: number, shift: boolean) => { b.pickVerse(v, shift || !anchor); setAnchor(!anchor && !shift); };
  return <Screen>
    <Box grow style={{ margin: 16 }} title="Bible" actions={<Btn small>✕</Btn>}>
      <Row gap={8} center>
        <Field grow placeholder="Type to jump: jn 3 16, awit 23, or words" value={query} onChange={q => { setQuery(q); b.typed(q); }}/>
        <Versions b={b}/>
      </Row>
      <Row grow gap={10}>
        <Col w={360} gap={6} scroll>
          {[false, true].map(nt => <Col key={String(nt)} gap={4}>
            <Muted>{nt ? 'New Testament' : 'Old Testament'}</Muted>
            <Grid cols={6} gap={2}>{books.map((bk, i) => bk.nt === nt && <Btn key={bk.en} small on={r?.book === i} title={bk.en} onClick={() => b.pickBook(i)}>{bk.short}</Btn>)}</Grid>
          </Col>)}
        </Col>
        <Col w={200} gap={4} scroll>
          <Muted>{r ? books[r.book].en : 'Chapter'}</Muted>
          <Grid cols={5} gap={2}>{r && Array.from({ length: books[r.book].chapters }, (_, i) => <Btn key={i} small on={r.chapter === i + 1} onClick={() => b.pickChapter(i + 1)}>{i + 1}</Btn>)}</Grid>
        </Col>
        <Col w={200} gap={4} scroll>
          <Muted>Verses {anchor ? ', click start' : ', click end'}</Muted>
          <Grid cols={5} gap={2}>{b.verses.map(v => <span key={v} onClick={e => verse(v, e.shiftKey)}><Btn small wide tally={r && v >= r.from && v <= r.to ? 'sel' : undefined}>{v}</Btn></span>)}</Grid>
        </Col>
        <Col grow gap={6}>
          <Slides b={b}/>
        </Col>
      </Row>
      <Hints items={[['Click', 'start verse'], ['Click again', 'end verse'], ['Shift+click', 'extend'], ['Double-click a slide', 'show that verse']]}/>
      <Actions b={b}/>
    </Box>
  </Screen>;
}
