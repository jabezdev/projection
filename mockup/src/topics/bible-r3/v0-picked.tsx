import { useState } from 'react';
import { Box, Btn, Col, Field, Muted, Row, Screen } from '../../kit';
import { parseRef, refLabel, searchText } from '../../data/bible';
import { BookPane, BottomBar, ChapterPane, Marked, SlidesPane, VerseGrid, isRef, useBible } from '../bible-r2/shell';

export const title = 'Paint verses, search marks';
export const idea = 'Verses work like painting: drag over unpicked verses to add them, start on a picked one to erase. Gaps are just verses you did not paint. Search marks the grids: books get a hit count, chapters a dot, verses a ◆, so you see where the words are and paint around them.';

export default function Variant() {
  const b = useBible();
  const [query, setQuery] = useState('');
  const hits = query && !isRef(query) ? searchText(query) : [];
  const type = (q: string) => { setQuery(q); const r = parseRef(q); if (r) b.go(r); };
  return <Screen>
    <Box grow style={{ margin: 16 }} title="Bible" actions={<Btn small>✕</Btn>}>
      <Row gap={6} center>
        <Field grow placeholder="Reference or words: “new every morning”" value={query} onChange={type}/>
        {b.picks.length > 0 && <Btn small onClick={b.clear}>Clear picks</Btn>}
      </Row>
      {hits.length > 0 && <Row gap={4} wrap>
        <Muted>{hits.length} found:</Muted>
        {hits.slice(0, 6).map((h, i) => <Btn key={i} small title={h.text} onClick={() => b.jump(h.ref)}>{refLabel(h.ref)}</Btn>)}
      </Row>}
      {hits[0] && <Muted><Marked text={`${refLabel(hits[0].ref)}  ${hits[0].text}`} query={query}/></Muted>}
      <Row grow gap={10}>
        <BookPane b={b} marks={i => hits.filter(h => h.ref.book === i).length}/>
        <ChapterPane b={b} marks={c => hits.filter(h => h.ref.book === b.view.book && h.ref.chapter === c).length}/>
        <Col grow gap={6}>
          <VerseGrid b={b} mode={v => b.isPicked(v) ? 'remove' : 'add'} marks={v => hits.some(h => h.ref.book === b.view.book && h.ref.chapter === b.view.chapter && h.ref.from === v)} hint="Drag paints, start on a picked verse to erase"/>
        </Col>
        <SlidesPane b={b}/>
      </Row>
      <BottomBar b={b}/>
    </Box>
  </Screen>;
}
