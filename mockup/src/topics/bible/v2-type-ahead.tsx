import { useState } from 'react';
import { Box, Btn, Col, Kbd, Muted, Row, Screen } from '../../kit';
import { books, matchBooks, parseRef, refLabel, searchWords } from '../../data/bible';
import { Actions, Hints, Versions, inRange, text, useBible, useKeepInView } from './shell';

export const title = 'Type-ahead palette';
export const idea = 'A command-palette: the box suggests as you type, step by step (book → chapter → verse), with the completion ghosted in. Tab accepts, arrows move. The chapter shows underneath with the range marked; Shift+↑↓ grows it. Words that are not a book run a search.';

function suggestions(q: string) {
  const t = q.trim();
  const m = t.match(/^(\d?\s*[a-zA-Z ]+?)\s*(\d+)?(?::(\d*))?$/);
  if (!m) return [];
  const found = matchBooks(m[1]);
  if (!found.length) return searchWords(t).map(h => ({ label: refLabel(h.ref), hint: h.text }));
  const book = found[0];
  if (!m[2]) return found.slice(0, 6).map(i => ({ label: `${books[i].en} `, hint: `${books[i].tl}, ${books[i].chapters} chapters` }));
  if (m[3] === undefined) return [1, 2, 3, 4, 5, 6].map(n => Number(m[2]) * 1 + n - 1).filter(n => n <= books[book].chapters).map(n => ({ label: `${books[book].en} ${n}:`, hint: 'chapter' }));
  return [16, 17, 18].map(v => ({ label: `${books[book].en} ${m[2]}:${m[3] || v}${m[3] ? '' : ''}`, hint: 'verse' }));
}

export default function Variant() {
  const b = useBible();
  const keep = useKeepInView(b);
  const [query, setQuery] = useState('jn 3:');
  const [hi, setHi] = useState(0);
  const list = suggestions(query);
  const accept = (label: string) => { setQuery(label); setHi(0); b.typed(label); };
  return <Screen>
    <Row grow center style={{ justifyContent: 'center' }}>
      <Box w={760} h={720} title="Bible" actions={<Versions b={b}/>}>
        <Col gap={0}>
          <Row center gap={6} style={{ border: '2px solid #000', padding: '8px 10px', fontSize: 18 }}>
            <input value={query} onChange={e => { setQuery(e.target.value); setHi(0); if (parseRef(e.target.value)) b.typed(e.target.value); }} style={{ border: 0, outline: 0, font: 'inherit', flex: 1 }}/>
            <Muted>{list[hi]?.label.slice(query.length)}</Muted><Kbd>Tab</Kbd>
          </Row>
          <Col gap={0} style={{ border: '1px solid #000', borderTop: 0 }}>
            {list.slice(0, 6).map((s, i) => <div key={s.label + i} onClick={() => accept(s.label)} className={`wf-list-item${i === hi ? ' is-sel' : ''}`}><b>{s.label}</b><Muted>{s.hint}</Muted></div>)}
          </Col>
        </Col>
        <Col grow scroll gap={2}>
          <Muted>{b.ref ? `${books[b.ref.book].en} ${b.ref.chapter} — the marked verses become slides` : ''}</Muted>
          {b.verses.map(v => <div key={v} ref={v === b.ref?.from ? keep : undefined}><Row gap={8} style={{ padding: '3px 6px', ...(inRange(b, v) && { background: '#ddd', borderLeft: '3px solid #000' }) }}>
            <span onClick={e => b.pickVerse(v, e.shiftKey)} style={{ cursor: 'pointer', width: 22 }}><b>{v}</b></span>
            <span style={{ flex: 1 }}>{text(b, v)}</span>
            {b.parallel && <span style={{ flex: 1 }}><Muted>{text(b, v, b.second)}</Muted></span>}
          </Row></div>)}
        </Col>
        <Hints items={[['Tab', 'accept'], ['↑ ↓', 'move'], ['Shift+↑↓', 'grow range'], ['Enter', 'show now'], ['Ctrl+Enter', 'add to the end']]}/>
        <Actions b={b} extra={<Btn small onClick={() => accept('Psalms 23:1-6')}>Try Psalm 23</Btn>}/>
      </Box>
    </Row>
  </Screen>;
}
