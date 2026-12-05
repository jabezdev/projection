import { Col, Row } from '../../kit';
import { ItemMenu } from '../../blocks';
import { service } from '../../data/service';
import { useOperator } from '../../data/operator';
import { ItemHead, PartKeys, Workspace, hasParts } from './shell';

export const title = 'Picked: flat + inspector';
export const idea = 'Round 1’s v0 list as it is today, with v3’s inspector docked below: › opens an item there for quick word and order edits.';

export default function Variant() {
  const op = useOperator();
  return <Workspace op={op} list={inspect => <Col gap={8}>
    {service.sections.map(section => <Col key={section.id} gap={3}>
      <Row center gap={4}><b className="wf-grow">▾ {section.title}</b><ItemMenu/></Row>
      {section.items.map(item => <Col key={item.id} gap={2}>
        <ItemHead op={op} item={item} inspect={inspect}/>
        {hasParts(item) && <div style={{ paddingLeft: 12 }}><PartKeys op={op} item={item}/></div>}
      </Col>)}
    </Col>)}
  </Col>}/>;
}
