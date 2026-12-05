import { Col, Muted, Row, Tag } from '../../kit';
import { partAt, partsOf } from '../schedule-column/shell';
import { Body, Headline, Shell, sections, useStream } from './parts';

export const title = 'Sticky headers';
export const idea = 'Section and item headers stick to the top while their lines scroll under them, so even deep inside a long song you read “Praise & Worship › Morning Light” and its part order, with the current part marked.';

const stick = (top: number, z: number) => ({ position: 'sticky' as const, top, zIndex: z, background: 'var(--paper)' });

export default function Variant() {
  const s = useStream();
  const { op } = s;
  return <Shell s={s}>
    {sections.map((section, n) => <Col key={section.id} gap={0}>
      <Row center gap={8} style={{ ...stick(0, 3), height: 32, padding: '0 12px', borderBottom: '3px solid var(--ink)' }}>
        <b className="wf-grow" style={{ fontSize: 14 }}>{section.title.toUpperCase()}</b>
        {s.liveSection?.id === section.id && <Tag round>● live here</Tag>}
        <Muted>section {n + 1} of {sections.length}, {section.items.length} items</Muted>
      </Row>
      {section.items.map(item => {
        const live = op.isOnAir(item.id);
        const current = live && op.onAir ? partAt(item, op.onAir.index) : null;
        return <Col key={item.id} gap={0}>
          <div style={{ ...stick(32, 2), padding: '6px 12px', borderBottom: '1.5px solid var(--ink)' }}>
            <Headline item={item} w={40} live={live} right={item.kind === 'song' && <Row gap={2}>
              {partsOf(item).map(p => <Tag key={p.start}>{current?.start === p.start ? <b>[{p.code}]</b> : p.code}</Tag>)}
            </Row>}/>
          </div>
          <Body op={op} item={item} grid={s.grid}/>
        </Col>;
      })}
    </Col>)}
  </Shell>;
}
