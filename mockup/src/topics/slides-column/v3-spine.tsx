import { Col, Muted, Row } from '../../kit';
import { Body, Shell, Thumb, detail, sections, useStream } from './parts';

export const title = 'Spine and gutter';
export const idea = 'Bold: two gutters on the left, like a document outline. A thick section spine runs the full height of the section with its name turned sideways; an item gutter holds the number, thumbnail and title and stays in view while that item’s lines scroll.';

const stick = { position: 'sticky' as const, top: 0 };

export default function Variant() {
  const s = useStream();
  return <Shell s={s}>
    {sections.map((section, n) => <Row key={section.id} gap={0} style={{ borderBottom: '3px solid var(--ink)' }}>
      <div style={{ width: 34, flexShrink: 0, borderRight: '4px solid var(--ink)' }}>
        <b style={{ ...stick, display: 'block', writingMode: 'vertical-rl', padding: '10px 8px', fontSize: 13 }}>{n + 1}. {section.title.toUpperCase()}</b>
      </div>
      <Col grow gap={0}>
        {section.items.map((item, i) => <Row key={item.id} gap={0} style={{ borderTop: i > 0 ? '1.5px solid var(--ink)' : undefined }}>
          <div style={{ width: 128, flexShrink: 0, borderRight: '1px solid var(--ink)' }}>
            <Col gap={4} style={{ ...stick, padding: 8 }}>
              <Row center gap={6}><b style={{ fontSize: 16 }}>{n + 1}.{i + 1}</b>{s.op.isOnAir(item.id) && <b>● live</b>}</Row>
              <Thumb item={item} w={64}/>
              <b>{item.title}</b>
              <Muted>{detail(item)}</Muted>
            </Col>
          </div>
          <Col grow gap={0}><Body op={s.op} item={item} grid={s.grid}/></Col>
        </Row>)}
      </Col>
    </Row>)}
  </Shell>;
}
