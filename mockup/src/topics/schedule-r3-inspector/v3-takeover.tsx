import { Box, Btn, Col, Muted, Row } from '../../kit';
import { items } from '../../data/service';
import { onAirIndex } from '../schedule-column/shell';
import { BaseList, Frame, InspectorBody, ItemBox, None, type Ctx } from '../_schedule-r3/frame';

export const title = 'Takes the column';
export const idea = 'The list stays full height; › swaps the column to a full editor with ← back, and the on-air item stays pinned on top so you can still cue parts while editing.';

function List({ ctx }: { ctx: Ctx }) {
  if (ctx.follow !== 'Pinned') return <BaseList ctx={ctx}/>;
  const live = items[Math.max(0, onAirIndex(ctx.op))];
  return <Col grow gap={8}>
    <Row center gap={4}><Btn small onClick={() => ctx.setFollow('On air')}>← Schedule</Btn><Muted>Editing for this service</Muted></Row>
    {live.id !== ctx.item.id && <><Muted>ON AIR</Muted><ItemBox ctx={ctx} item={live}/></>}
    <Box grow title={<>✎ {ctx.item.title}</>}><Col grow scroll><InspectorBody key={ctx.item.id} op={ctx.op} item={ctx.item}/></Col></Box>
  </Col>;
}

export default function Variant() {
  return <Frame List={List} Inspector={None}/>;
}
