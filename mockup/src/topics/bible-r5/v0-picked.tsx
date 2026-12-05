import { useState } from 'react';
import { Btn, Col, Grid, Img, Muted, Output, Pop, Row, Screen, Segmented, Spacer, Toggle } from '../../kit';
import { books, parseRef, refLabel, searchText } from '../../data/bible';
import { Marked, isRef, useBible, type Bible } from '../bible-r2/shell';
import { backgrounds, looks } from '../bible-r3/shell';

export const title = 'Find left, slides right';
export const idea = 'Left half finds: search with a ✕ that clears, KJV / ADB / KJV + ADB under it, then books, chapters and verses. Right half is the slides. The bottom keeps the look tiles, a big Show now, and two small stacked buttons for adding without showing.';

type Hits = ReturnType<typeof searchText>;
const sup = (n: number) => n ? <sup>{n}</sup> : null;

export function Finder({ b, query, type, hits }: { b: Bible; query: string; type: (q: string) => void; hits: Hits }) {
  const count = (test: (h: Hits[number]) => boolean) => hits.filter(test).length;
  const version = b.parallel ? 'KJV + ADB' : b.translation;
  return <Col grow gap={8} style={{ paddingRight: 12, borderRight: '1px solid #000' }}>
    <Row center gap={0} style={{ border: '1px solid #000' }}>
      <input className="wf-field" style={{ border: 0, flex: 1 }} placeholder="Reference or words: “new every morning”" value={query} onChange={e => type(e.target.value)}/>
      <Btn small title="Clear the search and the picks" onClick={() => { type(''); b.clear(); }}>✕</Btn>
    </Row>
    <Segmented options={['KJV', 'ADB', 'KJV + ADB']} value={version} onChange={v => { b.setParallel(v === 'KJV + ADB'); b.setTranslation(v === 'ADB' ? 'ADB' : 'KJV'); }}/>
    {hits.length > 0 && <Col gap={4}>
      <Row gap={4} wrap center><Muted>{hits.length} found:</Muted>{hits.slice(0, 5).map((h, i) => <Btn key={i} small title={h.text} onClick={() => b.jump(h.ref)}>{refLabel(h.ref)}</Btn>)}</Row>
      <Muted><Marked text={hits[0].text} query={query}/></Muted>
    </Col>}
    <Row grow gap={10}>
      <Col w={190} gap={6} scroll>
        {[false, true].map(nt => <Col key={String(nt)} gap={3}>
          <Muted>{nt ? 'New Testament' : 'Old Testament'}</Muted>
          <Grid cols={4} gap={1}>{books.map((bk, i) => bk.nt === nt && <Btn key={bk.en} small on={b.view.book === i} title={`${bk.en} (${bk.tl})`} onClick={() => b.pickBook(i)}>{bk.short}{sup(count(h => h.ref.book === i))}</Btn>)}</Grid>
        </Col>)}
      </Col>
      <Col w={190} gap={4} scroll>
        <Muted>{books[b.view.book].en}</Muted>
        <Grid cols={5} gap={1}>{Array.from({ length: books[b.view.book].chapters }, (_, i) => <Btn key={i} small on={b.view.chapter === i + 1} onClick={() => b.pickChapter(i + 1)}>{i + 1}{sup(count(h => h.ref.book === b.view.book && h.ref.chapter === i + 1))}</Btn>)}</Grid>
      </Col>
      <Col grow gap={4} scroll>
        <Row><Muted>{books[b.view.book].en} {b.view.chapter}</Muted><Spacer/><Muted>Drag to paint, start on a picked one to erase</Muted></Row>
        <div className="wf-grid" style={{ gridTemplateColumns: 'repeat(6, minmax(0, 1fr))', gap: 1, userSelect: 'none' }}>
          {b.verses.map(v => {
            const hit = hits.some(h => h.ref.book === b.view.book && h.ref.chapter === b.view.chapter && h.ref.from === v);
            return <div key={v} onMouseDown={e => { e.preventDefault(); b.down(v, b.isPicked(v) ? 'remove' : 'add'); }} onMouseEnter={() => b.enter(v)}>
              <Btn small wide tally={b.isLive({ ...b.view, verse: v }) ? 'air' : b.isPicked(v) ? 'sel' : undefined}>{hit ? <u><b>{v}</b></u> : v}</Btn>
            </div>;
          })}
        </div>
      </Col>
    </Row>
  </Col>;
}

function Slides({ b }: { b: Bible }) {
  return <Col w={430} gap={6}>
    <Row center><b className="wf-grow">{b.label || 'Nothing picked yet'}</b><Muted>{b.picks.length} slides</Muted></Row>
    <Toggle label="Screen follows the picks" on={b.follow} onChange={b.setFollow}/>
    <Col grow scroll gap={4}>{b.picks.map(p => <div key={`${p.chapter}:${p.verse}`} onClick={() => b.onAir && b.follow && b.show(p)} onDoubleClick={() => b.show(p)} className={b.isLive(p) ? 'is-air' : undefined}>
      <Output name={`${books[p.book].en} ${p.chapter}:${p.verse}${b.isLive(p) ? ' ON AIR' : ''}`}>
        <Row gap={6} style={{ fontSize: 10, padding: 6 }}><span style={{ flex: 1 }}>{b.text(p)}</span>{b.parallel && <span style={{ flex: 1 }}>{b.text(p, b.second)}</span>}</Row>
      </Output>
    </div>)}</Col>
  </Col>;
}

const Tile = ({ name, value }: { name: string; value: string }) => <Col gap={2} w={110}><Img label={value} h={50}/><Muted>{name}</Muted></Col>;

export function Choices({ name, value, list, more, set }: { name: string; value: string; list: string[]; more: string; set: (v: string) => void }) {
  return <Pop label={<Tile name={name} value={value}/>} up right>
    <Row gap={6}>{list.map(l => <Btn key={l} on={l === value} onClick={() => set(l)}><Col gap={2} w={100}><Img h={44}/>{l}</Col></Btn>)}</Row>
    <Btn small wide>{more}</Btn>
  </Pop>;
}

export default function Variant() {
  const b = useBible();
  const [query, setQuery] = useState('');
  const hits = query && !isRef(query) ? searchText(query) : [];
  const type = (q: string) => { setQuery(q); const r = parseRef(q); if (r) b.go(r); };
  const none = !b.picks.length;
  return <Screen>
    <Col grow gap={8} className="wf-box" style={{ margin: 16 }}>
      <Row><b className="wf-grow">BIBLE</b><Btn small>✕</Btn></Row>
      <Row grow gap={12}>
        <Finder b={b} query={query} type={type} hits={hits}/>
        <Slides b={b}/>
      </Row>
      <Row center gap={10} style={{ borderTop: '1px solid #000', paddingTop: 8 }}>
        <Muted>{b.onAir ? `On air: ${b.label}` : b.added ? 'Added to the service' : ''}</Muted>
        <Spacer/>
        <Choices name="Look" value={b.look} list={looks} more="Edit looks…" set={b.setLook}/>
        <Choices name="Background" value={b.background} list={backgrounds} more="Pick from the library…" set={b.setBackground}/>
        <Row gap={3} style={{ alignItems: 'stretch' }}>
          <div style={{ width: 190, display: 'flex' }}><Btn grow big on disabled={none} kbd="Enter" onClick={() => b.show()}>Show now</Btn></div>
          <Col gap={3} w={190}>
            <Btn small disabled={none} kbd="Ctrl+Enter" onClick={b.add}>Add to the end</Btn>
            <Btn small disabled={none} onClick={b.add}>Add after the item on air</Btn>
          </Col>
        </Row>
      </Row>
    </Col>
  </Screen>;
}
