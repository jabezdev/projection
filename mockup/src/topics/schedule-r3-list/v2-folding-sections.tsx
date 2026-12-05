import { useState } from 'react';
import { Box, Btn, Col, Muted, Row } from '../../kit';
import { ItemMenu } from '../../blocks';
import { kindLabel, service, type Section } from '../../data/service';
import { distance } from '../schedule-column/shell';
import { Frame, ItemBox, type Ctx } from '../_schedule-r3/frame';

export const title = 'Folding sections';
export const idea = 'Finished sections fold to one ✓ line with a summary of what they hold; the section on air gets a heavy border, so the eye lands on the box that owns the live item.';

function Fold({ ctx, section }: { ctx: Ctx; section: Section }) {
  const live = section.items.some(i => distance(ctx.op, i) === 0);
  const done = section.items.every(i => distance(ctx.op, i) < 0);
  const [open, setOpen] = useState(!done);
  const head = <Row center gap={4}><Btn small onClick={() => setOpen(!open)}>{open ? '▾' : '▸'}</Btn><b className="wf-grow">{done ? '✓ ' : ''}{section.title}</b><Muted>{section.items.length}</Muted><ItemMenu/></Row>;
  if (!open) return <Box gap={2} style={{ padding: 4 }}>{head}<Muted>{section.items.map(i => `${kindLabel[i.kind]}: ${i.title}`).join(', ')}</Muted></Box>;
  return <Box gap={4} style={{ padding: 4, borderWidth: live ? 4 : undefined }}>
    {head}
    {section.items.map(item => <ItemBox key={item.id} ctx={ctx} item={item}/>)}
  </Box>;
}

function List({ ctx }: { ctx: Ctx }) {
  return <Col grow scroll gap={8}>{service.sections.map(section => <Fold key={section.id} ctx={ctx} section={section}/>)}</Col>;
}

export default function Variant() {
  return <Frame List={List}/>;
}
