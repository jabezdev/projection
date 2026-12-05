import { Col, Row } from '../../kit';
import { Shell, useStream } from '../slides-column/parts';
import { ItemCard, sections } from './cards';

export const title = 'Section and part gutters';
export const idea = 'First gutter is the sticky Section spine. Inside each song, the second gutter holds the part code (V1, C, V2, B) on a per-song basis, with horizontal part labels removed and the graphics cue lane on the right.';

export default function Variant() {
  const s = useStream();
  return <Shell s={s}>
    {sections.map((section, n) => <Row key={section.id} gap={0} style={{ borderBottom: '3px solid var(--ink)' }}>
      <div style={{ width: 34, flexShrink: 0, borderRight: '4px solid var(--ink)' }}>
        <b style={{ position: 'sticky', top: 0, display: 'block', writingMode: 'vertical-rl', padding: '10px 8px', fontSize: 13 }}>
          {n + 1}. {section.title.toUpperCase()}
        </b>
      </div>
      <Col grow gap={0}>
        {section.items.map((item, i) => <div key={item.id} style={{ borderTop: i > 0 ? '1.5px solid var(--ink)' : undefined }}>
          <ItemCard op={s.op} item={item} partMode="code"/>
        </div>)}
      </Col>
    </Row>)}
  </Shell>;
}
