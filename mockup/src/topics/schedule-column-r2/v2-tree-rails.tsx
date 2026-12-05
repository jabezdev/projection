import { Col, Muted, Row } from '../../kit';
import { ItemMenu } from '../../blocks';
import { service } from '../../data/service';
import { useOperator } from '../../data/operator';
import { ItemHead, PartKeys, Workspace, hasParts } from './shell';

export const title = 'Tree rails';
export const idea = 'Ownership by indentation, like a file tree: a thick rail runs down the left of everything a section owns, and a thin rail ties a song’s part keys to their item. Rows stay borderless.';

export default function Variant() {
  const op = useOperator();
  return <Workspace op={op} list={inspect => <Col gap={12}>
    {service.sections.map(section => <Col key={section.id} gap={3}>
      <Row center gap={4}><b className="wf-grow">▾ {section.title}</b><Muted>{section.items.length} item{section.items.length > 1 ? 's' : ''}</Muted><ItemMenu/></Row>
      <Col gap={4} style={{ borderLeft: '3px solid', paddingLeft: 8, marginLeft: 5 }}>
        {section.items.map(item => <Col key={item.id} gap={2}>
          <ItemHead op={op} item={item} inspect={inspect} bare/>
          {hasParts(item) && <div style={{ borderLeft: '1px solid', paddingLeft: 8, marginLeft: 14, paddingTop: 2, paddingBottom: 2 }}><PartKeys op={op} item={item}/></div>}
        </Col>)}
      </Col>
    </Col>)}
  </Col>}/>;
}
