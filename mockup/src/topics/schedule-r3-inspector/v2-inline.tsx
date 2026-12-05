import { useState } from 'react';
import { Box, Btn, Col, Row } from '../../kit';
import { service } from '../../data/service';
import { Frame, InspectorBody, ItemBox, None, SectionBox, type Ctx } from '../_schedule-r3/frame';

export const title = 'Opens in its box';
export const idea = 'No docked panel: › opens the editor inside the item’s own box, right under its part keys, so what you edit is visibly owned by that item. One item open at a time.';

function List({ ctx }: { ctx: Ctx }) {
  const [open, setOpen] = useState<string | null>(null);
  const local: Ctx = { ...ctx, inspected: open, inspect: id => setOpen(open === id ? null : id) };
  return <Col grow scroll gap={10}>
    {service.sections.map(section => <SectionBox key={section.id} section={section}>
      {section.items.map(item => <ItemBox key={item.id} ctx={local} item={item}>
        {open === item.id && <Box dashed gap={6} style={{ padding: 6, marginLeft: 12 }}>
          <InspectorBody op={ctx.op} item={item}/>
          <Row><span className="wf-grow"/><Btn small onClick={() => setOpen(null)}>Close</Btn></Row>
        </Box>}
      </ItemBox>)}
    </SectionBox>)}
  </Col>;
}

export default function Variant() {
  return <Frame List={List} Inspector={None}/>;
}
