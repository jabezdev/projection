import { Col, Muted, Row, Tag } from '../../kit';
import { itemById } from '../../data/service';
import { partAt } from '../schedule-column/shell';
import { Body, Headline, Shell, scrollTo, sections, useStream, type Stream } from './parts';

export const title = 'Chapters and map';
export const idea = 'Sections become chapter pages with a big number, and a thin map on the right shows the whole service to scale (each item as tall as its slides). The live item is filled in the map; click any block to jump there. A “Now” line on top names section, item and part.';

function Map({ s }: { s: Stream }) {
  const jump = (id: string) => scrollTo(s.box.current, s.box.current?.querySelector(`[data-item="${id}"]`), 0);
  return <Col gap={6} scroll w={120} style={{ padding: 6, borderLeft: 'var(--line)' }}>
    {sections.map((section, n) => <Col key={section.id} gap={2}>
      <Muted>{n + 1}. {section.title}</Muted>
      {section.items.map(item => <button key={item.id} className={`wf-btn is-small${s.op.isOnAir(item.id) ? ' is-air' : ''}`} onClick={() => jump(item.id)}
        style={{ height: Math.max(18, item.slides.length * 9), alignItems: 'flex-start', justifyContent: 'flex-start', overflow: 'hidden', fontSize: 10 }}>{item.title}</button>)}
    </Col>)}
  </Col>;
}

export default function Variant() {
  const s = useStream();
  const { op } = s;
  const item = op.onAir && itemById(op.onAir.itemId);
  const now = <Row center gap={6} style={{ padding: '4px 10px', borderBottom: '1px solid var(--ink)' }}>
    <b>Now:</b><span>{s.liveSection?.title}</span><span>›</span><span>{item?.title}</span>{item && op.onAir && <Tag>{partAt(item, op.onAir.index).name}</Tag>}
  </Row>;
  return <Shell s={s} side={<Map s={s}/>} top={now}>
    {sections.map((section, n) => <Col key={section.id} gap={0}>
      <Row center gap={12} style={{ padding: '18px 12px 10px', borderTop: '4px double var(--ink)', borderBottom: '1.5px solid var(--ink)' }}>
        <b style={{ fontSize: 30 }}>{String(n + 1).padStart(2, '0')}</b>
        <Col gap={0}><b style={{ fontSize: 17 }}>{section.title}</b><Muted>{section.items.map(i => i.title).join(', ')}</Muted></Col>
      </Row>
      {section.items.map(it => <Col key={it.id} gap={0}>
        <div data-item={it.id} style={{ padding: '6px 12px', borderBottom: '1px solid var(--ink)' }}><Headline item={it} w={40} live={op.isOnAir(it.id)}/></div>
        <Body op={op} item={it} grid={s.grid}/>
      </Col>)}
    </Col>)}
  </Shell>;
}
