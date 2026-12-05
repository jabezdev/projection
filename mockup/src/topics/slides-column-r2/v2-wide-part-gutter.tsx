import { Col, Row } from '../../kit';
import { Shell, useStream } from '../slides-column/parts';
import { ItemCard, sections } from './cards';

export const title = 'Full part names and slide gutter';
export const idea = 'Wider second gutter (84 px) spells out Verse 1, Chorus and Bridge in full, and uses the exact same second gutter for Slide sections (Intro, Point 1, Point 2) so songs and decks share one visual grammar.';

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
          <ItemCard op={s.op} item={item} partMode="name" />
        </div>)}
      </Col>
    </Row>)}
  </Shell>;
}
