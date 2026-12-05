import { useState } from 'react';
import { Box, Btn, Col, Field, Muted, Row, Select, Tabs } from '../../kit';
import { sectionOf, type Item } from '../../data/service';
import { Frame, GraphicsRow, InspectorBody, OrderEditor, SaveRow, type Ctx } from '../_schedule-r3/frame';

export const title = 'Docked, tabbed';
export const idea = 'The docked inspector is shorter and split into Words, Order, Graphics, Details tabs, so the schedule keeps more of the column.';

function Details({ item }: { item: Item }) {
  return <Col gap={4}>
    <Field label="Title" value={item.title}/>
    <Row gap={4}><Select label="Section" options={[sectionOf(item.id)?.title ?? '']}/><Select label="Background" options={['Song default', 'Worship loop', 'None']}/></Row>
    <Field label="Operator note" area={2} placeholder="Shown only to you"/>
  </Col>;
}

function Inspector({ ctx }: { ctx: Ctx }) {
  const [tab, setTab] = useState('Words');
  const { item, op } = ctx;
  return <Box basis={ctx.open ? 250 : undefined} title={<>✎ {item.title} <Muted>{ctx.follow}</Muted></>}
    actions={<><Btn small on={ctx.follow === 'On air'} onClick={() => ctx.setFollow('On air')}>Follow on air</Btn><Btn small onClick={() => ctx.setOpen(!ctx.open)}>{ctx.open ? '▾' : '▴'}</Btn></>}>
    {ctx.open && <>
      <Tabs tabs={['Words', 'Order', 'Graphics', 'Details']} active={tab} onChange={setTab}/>
      <Col grow scroll gap={6}>
        {tab === 'Words' && <InspectorBody key={item.id} op={op} item={item}/>}
        {tab === 'Order' && <><OrderEditor item={item}/><SaveRow/></>}
        {tab === 'Graphics' && (item.graphics ? <GraphicsRow item={item}/> : <Muted>No graphics. Add one from the motion editor.</Muted>)}
        {tab === 'Details' && <Details item={item}/>}
      </Col>
    </>}
  </Box>;
}

export default function Variant() {
  return <Frame Inspector={Inspector}/>;
}
