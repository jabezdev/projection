import { Col, Hr, Muted, Row } from '../../kit';
import { ItemMenu } from '../../blocks';
import { service, type Item } from '../../data/service';
import { useOperator, type Operator } from '../../data/operator';
import { partsOf } from '../schedule-column/shell';
import { ItemHead, PartKey, Workspace, hasParts, type Inspect } from './shell';

export const title = 'Outline + part strip';
export const idea = 'Outline numbers (3.1, 3.2) say which section owns an item, each section closes with an end rule, and a song’s parts are one strip glued under its row, each part as wide as its slides.';

function Entry({ op, item, n, inspect }: { op: Operator; item: Item; n: string; inspect: Inspect }) {
  return <Col gap={0}>
    <ItemHead op={op} item={item} inspect={inspect} prefix={<b>{n}</b>}/>
    {hasParts(item) && <Row gap={0} style={{ marginRight: 58 }}>
      {partsOf(item).map(p => <Row key={p.start} grow={p.count} gap={0}><PartKey op={op} item={item} part={p} grow/></Row>)}
    </Row>}
  </Col>;
}

export default function Variant() {
  const op = useOperator();
  return <Workspace op={op} list={inspect => <Col gap={18}>
    {service.sections.map((section, s) => <Col key={section.id} gap={4}>
      <Row center gap={4}><b className="wf-grow">{s + 1}, {section.title.toUpperCase()}</b><ItemMenu/></Row>
      <Hr/>
      {section.items.map((item, i) => <Entry key={item.id} op={op} item={item} n={`${s + 1}.${i + 1}`} inspect={inspect}/>)}
      <Row center gap={4}><Hr/><Muted>end {section.title}</Muted></Row>
    </Col>)}
  </Col>}/>;
}
