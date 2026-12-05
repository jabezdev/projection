import { useEffect, useRef, useState } from 'react';
import { Btn, Col, Muted, Output, Row, Screen, Spacer, Toggle } from '../../kit';
import { books, parseRef, searchText } from '../../data/bible';
import { isRef, useBible, type Bible } from '../bible-r2/shell';
import { backgrounds, looks } from '../bible-r3/shell';
import { Choices, Finder } from '../bible-r4/v1-split-sections';

export const title = 'Drag the split';
export const idea = 'The line between finding and slides can be dragged. The right column holds the slides with a size slider at its top right, and under them Look, Background, Show now and the two small Add buttons. No shortcut labels; Enter still shows.';

function Right({ b, w }: { b: Bible; w: number }) {
  const [size, setSize] = useState(300);
  const none = !b.picks.length;
  return <Col w={w} gap={6} style={{ paddingLeft: 12 }}>
    <Row center gap={6}>
      <b className="wf-grow">{b.label || 'Nothing picked yet'}</b>
      <Muted>Size</Muted><input type="range" min={140} max={Math.max(160, w - 30)} value={size} onChange={e => setSize(Number(e.target.value))} style={{ width: 90 }}/>
    </Row>
    <Row center><Toggle label="Screen follows the picks" on={b.follow} onChange={b.setFollow}/><Spacer/><Muted>{b.picks.length} slides</Muted></Row>
    <Col grow scroll>
      <div className="wf-grid" style={{ gridTemplateColumns: `repeat(auto-fill, minmax(${size}px, 1fr))`, gap: 4 }}>
        {b.picks.map(p => <div key={`${p.chapter}:${p.verse}`} onClick={() => b.onAir && b.follow && b.show(p)} onDoubleClick={() => b.show(p)}>
          <Output name={`${books[p.book].en} ${p.chapter}:${p.verse}${b.isLive(p) ? ' ON AIR' : ''}`}>
            <Row gap={6} style={{ fontSize: size < 220 ? 8 : 10, padding: 6 }}><span style={{ flex: 1 }}>{b.text(p)}</span>{b.parallel && <span style={{ flex: 1 }}>{b.text(p, b.second)}</span>}</Row>
          </Output>
        </div>)}
      </div>
    </Col>
    <Row gap={6} style={{ borderTop: '1px solid #000', paddingTop: 8 }}>
      <Choices name="Look" value={b.look} list={looks} more="Edit looks…" set={b.setLook}/>
      <Choices name="Background" value={b.background} list={backgrounds} more="Pick from the library…" set={b.setBackground}/>
    </Row>
    <Row gap={3} style={{ alignItems: 'stretch' }}>
      <div style={{ flex: 1, display: 'flex' }}><Btn grow big on disabled={none} onClick={() => b.show()}>Show now</Btn></div>
      <Col gap={3} grow>
        <Btn small disabled={none} onClick={b.add}>Add to the end</Btn>
        <Btn small disabled={none} onClick={b.add}>Add after the item on air</Btn>
      </Col>
    </Row>
    <Muted>{b.onAir ? `On air: ${b.label}` : b.added ? 'Added to the service' : ''}</Muted>
  </Col>;
}

export default function Variant() {
  const b = useBible();
  const [query, setQuery] = useState('');
  const [right, setRight] = useState(440);
  const box = useRef<HTMLDivElement>(null);
  const dragging = useRef(false);
  const hits = query && !isRef(query) ? searchText(query) : [];
  const type = (q: string) => { setQuery(q); const r = parseRef(q); if (r) b.go(r); };

  useEffect(() => {
    const move = (e: MouseEvent) => {
      if (!dragging.current || !box.current) return;
      const rect = box.current.getBoundingClientRect();
      setRight(Math.min(rect.width - 660, Math.max(300, rect.right - e.clientX)));
    };
    const up = () => { dragging.current = false; };
    window.addEventListener('mousemove', move);
    window.addEventListener('mouseup', up);
    return () => { window.removeEventListener('mousemove', move); window.removeEventListener('mouseup', up); };
  }, []);

  return <Screen>
    <Col grow gap={8} className="wf-box" style={{ margin: 16 }}>
      <Row><b className="wf-grow">BIBLE</b><Btn small>✕</Btn></Row>
      <div ref={box} className="wf-row wf-grow" style={{ minHeight: 0 }} onKeyDown={e => { if (e.key === 'Enter' && b.picks.length) b.show(); }}>
        <Finder b={b} query={query} type={type} hits={hits}/>
        <div title="Drag to resize" onMouseDown={e => { e.preventDefault(); dragging.current = true; }}
          style={{ width: 9, cursor: 'col-resize', display: 'flex', alignItems: 'center', justifyContent: 'center', flexShrink: 0 }}>
          <span style={{ width: 3, height: 40, borderLeft: '1px solid #000', borderRight: '1px solid #000' }}/>
        </div>
        <Right b={b} w={right}/>
      </div>
    </Col>
  </Screen>;
}
