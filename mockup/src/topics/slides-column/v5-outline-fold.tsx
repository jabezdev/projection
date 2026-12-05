import { useState } from 'react';
import { Btn, Col, Muted, Row, Tag } from '../../kit';
import { Body, Shell, Thumb, sections, useStream } from './parts';

export const title = 'Numbered outline';
export const idea = 'Bold: an outline numbered like a document (3, 3.1, 3.2). Sections you have finished fold to one line on their own, the live and later sections stay open, and any section opens or folds with one click, so the scroll stays short without leaving the long stream.';

export default function Variant() {
  const s = useStream(false);
  const live = sections.findIndex(x => x.id === s.liveSection?.id);
  const [open, setOpen] = useState(() => sections.map((_, n) => n >= live));
  const flip = (n: number) => setOpen(o => o.map((v, k) => k === n ? !v : v));
  return <Shell s={s} top={<Row gap={4} style={{ padding: '4px 10px', borderBottom: '1px solid var(--ink)' }}>
    <Btn small onClick={() => setOpen(sections.map((_, n) => n >= live))}>Fold what is done</Btn><Btn small onClick={() => setOpen(sections.map(() => true))}>Open all</Btn>
  </Row>}>
    {sections.map((section, n) => <Col key={section.id} gap={0} style={{ borderBottom: '1.5px solid var(--ink)' }}>
      <button className="wf-list-item" style={{ marginTop: 0, border: 'none', padding: '10px 12px' }} onClick={() => flip(n)}>
        <b style={{ fontSize: 20, width: 34 }}>{n + 1}</b><b className="wf-grow" style={{ fontSize: 16 }}>{section.title}</b>
        {n < live && <Muted>✓ done</Muted>}{n === live && <Tag round>● live</Tag>}<span>{open[n] ? '▾' : '▸'}</span>
      </button>
      {!open[n] && <div style={{ padding: '0 12px 8px 46px' }}><Muted>{section.items.map(i => i.title).join(', ')}</Muted></div>}
      {open[n] && section.items.map((item, i) => <Col key={item.id} gap={0} style={{ paddingLeft: 34 }}>
        <Row center gap={8} style={{ padding: '6px 12px 6px 0', borderTop: '1px solid var(--ink)' }}>
          <b style={{ width: 28 }}>{n + 1}.{i + 1}</b><Thumb item={item} w={36}/><b className="wf-grow">{item.title}</b>
          {s.op.isOnAir(item.id) && <Tag round>● live</Tag>}
        </Row>
        <Body op={s.op} item={item} grid={s.grid}/>
      </Col>)}
    </Col>)}
  </Shell>;
}
