import { Box, Col, Muted } from '../../kit';
import { ItemMenu } from '../../blocks';
import { service } from '../../data/service';
import { useOperator } from '../../data/operator';
import { ItemHead, PartKeys, Workspace, hasParts } from './shell';

export const title = 'Nested boxes';
export const idea = 'Ownership by containment: each section is a box, each item is a box inside it, and a song’s parts sit in a dashed tray inside the item. Dots on a part key count its slides.';

export default function Variant() {
  const op = useOperator();
  return <Workspace op={op} list={inspect => <Col gap={10}>
    {service.sections.map(section => <Box key={section.id} gap={4} title={<>▾ {section.title} <Muted>{section.items.length}</Muted></>} actions={<ItemMenu/>}>
      {section.items.map(item => <Box key={item.id} gap={4} style={{ padding: 4 }}>
        <ItemHead op={op} item={item} inspect={inspect} bare/>
        {hasParts(item) && <Box dashed style={{ padding: 4, marginLeft: 12 }}><PartKeys op={op} item={item}/></Box>}
      </Box>)}
    </Box>)}
  </Col>}/>;
}
