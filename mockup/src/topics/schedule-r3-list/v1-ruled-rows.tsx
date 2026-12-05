import { Box, Col, Hr } from '../../kit';
import { service } from '../../data/service';
import { Frame, ItemHead, PartKeys, SectionBox, hasParts, type Ctx } from '../_schedule-r3/frame';

export const title = 'Section box, ruled rows';
export const idea = 'Only sections are boxes; items inside are split by thin rules, and a song’s parts sit indented in a dashed tray, so there is one box level less to read.';

function List({ ctx }: { ctx: Ctx }) {
  return <Col grow scroll gap={10}>
    {service.sections.map(section => <SectionBox key={section.id} section={section}>
      <Hr/>
      {section.items.map(item => <Col key={item.id} gap={3}>
        <ItemHead ctx={ctx} item={item}/>
        {hasParts(item) && <Box dashed style={{ padding: 4, marginLeft: 12 }}><PartKeys op={ctx.op} item={item}/></Box>}
        <Hr/>
      </Col>)}
    </SectionBox>)}
  </Col>;
}

export default function Variant() {
  return <Frame List={List}/>;
}
