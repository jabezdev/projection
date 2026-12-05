import { useState } from 'react';
import { Box, Btn, Col, Field, Kbd, Muted, Row, Screen, Segmented, Tag } from '../../kit';
import { parseRef, refLabel, searchText } from '../../data/bible';
import { BookPane, BottomBar, ChapterPane, Marked, SlidesPane, VerseGrid, isRef, useBible } from './shell';

export const title = 'Drag, Ctrl adds';
export const idea = 'Drag across verses to pick a run. Hold Ctrl and drag again to add more and skip the ones between; Ctrl+click a picked verse to drop it. Search drops a ranked list under the box: matched words underlined, Old/New filter, click to pick, Ctrl+click to add.';

export default function Variant() {
  const b = useBible();
  const [query, setQuery] = useState('');
  const [scope, setScope] = useState('All');
  const hits = query && !isRef(query) ? searchText(query, scope === 'Old' ? 'ot' : scope === 'New' ? 'nt' : 'all').slice(0, 8) : [];
  const type = (q: string) => { setQuery(q); const r = parseRef(q); if (r) b.go(r); };
  return <Screen>
    <Box grow style={{ margin: 16 }} title="Bible" actions={<Btn small>✕</Btn>}>
      <Col gap={0} style={{ position: 'relative' }}>
        <Row gap={6} center>
          <Field grow placeholder="jn 3 16, awit 23, or any words you remember: “eagles renew strength”" value={query} onChange={type}/>
          <Btn small onClick={() => type('wings eagles')}>Try words</Btn>
        </Row>
        {hits.length > 0 && <Col gap={0} style={{ position: 'absolute', top: 34, left: 0, right: 0, zIndex: 5, background: '#fff', border: '2px solid #000' }}>
          <Row center gap={6} style={{ padding: 4 }}><Muted>{hits.length} verses</Muted><Segmented options={['All', 'Old', 'New']} value={scope} onChange={setScope}/><Muted>Enter picks the first, Ctrl+click adds</Muted></Row>
          {hits.map((h, i) => <div key={i} className="wf-list-item" onClick={e => { b.go(h.ref, e.ctrlKey); setQuery(''); }}>
            <b style={{ width: 130 }}>{refLabel(h.ref)}</b><span className="wf-grow"><Marked text={h.text} query={query}/></span><Tag>{h.translation}</Tag>
          </div>)}
        </Col>}
      </Col>
      <Row grow gap={10}>
        <BookPane b={b}/>
        <ChapterPane b={b}/>
        <VerseGrid b={b} mode={(v, e) => e.ctrlKey ? (b.isPicked(v) ? 'remove' : 'add') : 'replace'} hint={<><Kbd>Drag</Kbd> pick, <Kbd>Ctrl+drag</Kbd> add more</>}/>
        <SlidesPane b={b}/>
      </Row>
      <BottomBar b={b}/>
    </Box>
  </Screen>;
}
