import { Box, Btn, Col, Row } from '../../kit';
import { service, type Item } from '../../data/service';
import type { Operator } from '../../data/operator';
import { partsOf } from '../schedule-column/shell';
import { Frame, ItemHead, SectionBox, airTally, hasParts, type Ctx } from '../_schedule-r3/frame';

export const title = 'Boxes all the way down';
export const idea = 'Each song part is its own little box: its name starts it, its slide keys sit inside it. Section › item › part › slide all read as containment, and a single slide is one click.';

function Parts({ op, item }: { op: Operator; item: Item }) {
  return <Row wrap gap={3} style={{ paddingLeft: 12 }}>
    {partsOf(item).map(p => <Box key={p.start} gap={2} style={{ padding: 2 }}>
      <Row gap={2}>
        <Btn small tally={airTally(op, item, p)} onClick={() => op.cue(item.id, p.start)}><b>{p.code}</b></Btn>
        {p.count > 1 && Array.from({ length: p.count }, (_, i) => <Btn key={i} small tally={airTally(op, item, p, p.start + i)} onClick={() => op.cue(item.id, p.start + i)}>{i + 1}</Btn>)}
      </Row>
    </Box>)}
  </Row>;
}

function List({ ctx }: { ctx: Ctx }) {
  return <Col grow scroll gap={10}>
    {service.sections.map(section => <SectionBox key={section.id} section={section}>
      {section.items.map(item => <Box key={item.id} gap={4} style={{ padding: 4 }}>
        <ItemHead ctx={ctx} item={item}/>
        {hasParts(item) && <Parts op={ctx.op} item={item}/>}
      </Box>)}
    </SectionBox>)}
  </Col>;
}

export default function Variant() {
  return <Frame List={List}/>;
}
