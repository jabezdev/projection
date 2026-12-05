import { Fragment } from 'react';
import { Col, Row } from '../../kit';
import { Body, Shell, sections, useStream } from './parts';

export const title = 'Current stream';
export const idea = 'Today: a section is a big grey bar with a rule, an item is a title bar, song parts get a rail label, lines are numbered 1 to n inside each item. Nothing sticks while you scroll.';

export default function Variant() {
  const s = useStream();
  return <Shell s={s}>
    {sections.map(section => <Fragment key={section.id}>
      <Row center gap={10} style={{ padding: '14px 12px', borderTop: '3px solid var(--ink)', borderBottom: '3px solid var(--ink)' }}>
        <b style={{ fontSize: 18 }}>{section.title}</b><div className="wf-grow" style={{ borderTop: '1px solid var(--ink)' }}/>
      </Row>
      {section.items.map(item => <Col key={item.id} gap={0}>
        <b style={{ padding: '8px 12px', fontSize: 15, borderBottom: '1px solid var(--ink)' }}>{item.title}</b>
        <Body op={s.op} item={item} grid={s.grid}/>
      </Col>)}
    </Fragment>)}
  </Shell>;
}
