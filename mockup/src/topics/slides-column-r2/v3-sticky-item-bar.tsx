import { Col, Row } from '../../kit';
import { Shell, useStream } from '../slides-column/parts';
import { ItemCard, sections } from './cards';

export const title = 'Sticky item headers';
export const idea = 'Same section spine and per-song part gutter, plus each item’s title bar stays pinned at the top while its lines or slides scroll underneath, so you never lose track of which song or deck you are in.';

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
          <ItemCard op={s.op} item={item} partMode="name" sticky />
        </div>)}
      </Col>
    </Row>)}
  </Shell>;
}
