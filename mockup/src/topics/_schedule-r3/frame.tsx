import { useState, type ComponentType, type ReactNode } from 'react';
import { Box, Btn, Col, Field, Muted, Pop, Row, Screen, Segmented, Tag, type Tally } from '../../kit';
import { AddItemMenu, ItemMenu, ServiceHeader, ToolButtons } from '../../blocks';
import { itemById, items, kindLabel, service, type Item, type Section } from '../../data/service';
import { useOperator, type Operator } from '../../data/operator';
import { ArrangementEditor, onAirIndex, partsOf, uniqueParts, type Part } from '../schedule-column/shell';

export type Ctx = {
  op: Operator; item: Item; inspected: string | null; inspect: (id: string) => void;
  follow: string; setFollow: (follow: string) => void; open: boolean; setOpen: (open: boolean) => void;
};
export type Slot = ComponentType<{ ctx: Ctx }>;

const holds = (part: Part, index?: number) => index !== undefined && index >= part.start && index < part.start + part.count;
export const hasParts = (item: Item) => partsOf(item).length > 1;

export function airTally(op: Operator, item: Item, part?: Part, slide?: number): Tally {
  const at = (cue: { itemId: string; index: number } | null) => cue?.itemId === item.id && (slide !== undefined ? cue.index === slide : !part || holds(part, cue.index));
  return at(op.waiting) ? 'sel' : at(op.onAir) && 'air';
}

export function Frame({ Header = BaseHeader, List = BaseList, Inspector = BaseInspector, Footer = BaseFooter }: { Header?: Slot; List?: Slot; Inspector?: Slot; Footer?: Slot }) {
  const op = useOperator();
  const [follow, setFollow] = useState('On air');
  const [pinned, setPinned] = useState(items[0].id);
  const [open, setOpen] = useState(true);
  const item = follow === 'Pinned' ? itemById(pinned) : items[Math.max(0, onAirIndex(op))];
  const ctx: Ctx = { op, item, inspected: open ? item.id : null, inspect: id => { setPinned(id); setFollow('Pinned'); setOpen(true); }, follow, setFollow, open, setOpen };
  return <Screen>
    <Box grow>
      <Header ctx={ctx}/>
      <List ctx={ctx}/>
      <Inspector ctx={ctx}/>
      <Footer ctx={ctx}/>
    </Box>
  </Screen>;
}

export const None = () => null;

export function ScheduleBar({ children }: { children?: ReactNode }) {
  return <Row center gap={4}>
    {children ?? <b className="wf-grow">Schedule {items.length}</b>}
    <Btn small title="Jump to on air">⌖</Btn><Btn small title="Undo (Ctrl+Z)">↶</Btn><AddItemMenu/>
    <Pop label="⋯" right small>{['Redo', 'New section', 'Collapse all', 'Expand all', 'Remove empty sections'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop>
  </Row>;
}

export function BaseHeader() {
  return <Col gap={4}>
    <ServiceHeader/>
    <span className="wf-muted">{service.when}, {service.leader}</span>
    <ScheduleBar/>
  </Col>;
}

export function ItemHead({ ctx, item }: { ctx: Ctx; item: Item }) {
  const live = ctx.op.isOnAir(item.id);
  return <Row center gap={4}>
    <button className={`wf-list-item wf-grow${live ? ' is-air' : ''}`} style={{ border: 'none' }} onClick={() => ctx.op.cue(item.id, 0)}>
      <Tag>{kindLabel[item.kind]}</Tag><span className="wf-grow">{item.title}</span>{live && <b>ON AIR</b>}
      {item.graphics && <Tag round>✦ {item.graphics.length}</Tag>}
    </button>
    <Btn small tally={ctx.inspected === item.id && 'sel'} title="Open in the inspector" onClick={() => ctx.inspect(item.id)}>›</Btn>
    <ItemMenu/>
  </Row>;
}

export function PartKey({ op, item, part }: { op: Operator; item: Item; part: Part }) {
  return <Btn small tally={airTally(op, item, part)} title={`${part.name}, ${part.count} slide${part.count > 1 ? 's' : ''}`} onClick={() => op.cue(item.id, part.start)}>
    {part.code}{part.count > 1 && <Muted>{' •'.repeat(part.count)}</Muted>}
  </Btn>;
}

export const PartKeys = ({ op, item }: { op: Operator; item: Item }) =>
  <Row wrap gap={3}>{partsOf(item).map(p => <PartKey key={p.start} op={op} item={item} part={p}/>)}</Row>;

export const SectionBox = ({ section, children, title }: { section: Section; children: ReactNode; title?: ReactNode }) =>
  <Box gap={4} title={title ?? <>▾ {section.title} <Muted>{section.items.length}</Muted></>} actions={<ItemMenu/>}>{children}</Box>;

export function ItemBox({ ctx, item, children }: { ctx: Ctx; item: Item; children?: ReactNode }) {
  return <Box gap={4} style={{ padding: 4 }}>
    <ItemHead ctx={ctx} item={item}/>
    {hasParts(item) && <Box dashed style={{ padding: 4, marginLeft: 12 }}><PartKeys op={ctx.op} item={item}/></Box>}
    {children}
  </Box>;
}

export function BaseList({ ctx }: { ctx: Ctx }) {
  return <Col grow scroll gap={10}>
    {service.sections.map(section => <SectionBox key={section.id} section={section}>
      {section.items.map(item => <ItemBox key={item.id} ctx={ctx} item={item}/>)}
    </SectionBox>)}
  </Col>;
}

function Words({ op, item }: { op: Operator; item: Item }) {
  const [words, setWords] = useState(() => Object.fromEntries(uniqueParts(item).map(p => [p.code, p.text])));
  return <>{uniqueParts(item).map(p => <Row key={p.code} gap={4}>
    <Btn small tally={airTally(op, item, p)} onClick={() => op.cue(item.id, p.start)}>{p.code}</Btn>
    <Field grow area={Math.min(4, p.text.split('\n').length)} value={words[p.code]} onChange={text => setWords({ ...words, [p.code]: text })}/>
  </Row>)}</>;
}

export const SaveRow = () => <Row gap={4}><Btn small>Save</Btn><Btn small>Save to song too</Btn></Row>;
export const OrderEditor = ({ item }: { item: Item }) => item.kind === 'song' ? <><Muted>Order, this service</Muted><ArrangementEditor item={item}/></> : null;
export const GraphicsRow = ({ item }: { item: Item }) => item.graphics ? <Row wrap gap={4}><Muted>Graphics</Muted>{item.graphics.map(g => <Tag key={g.id} round>✦ {g.label}</Tag>)}<Btn small>Edit…</Btn></Row> : null;

export function InspectorBody({ op, item }: { op: Operator; item: Item }) {
  return <Col gap={6}>
    <Row center gap={4}><Tag>{kindLabel[item.kind]}</Tag><Field grow value={item.title}/></Row>
    <OrderEditor item={item}/>
    <Words op={op} item={item}/>
    <GraphicsRow item={item}/>
    <SaveRow/>
  </Col>;
}

export function BaseInspector({ ctx }: { ctx: Ctx }) {
  return <Box basis={ctx.open ? 320 : undefined} title={<>Inspector, {ctx.item.title}</>}
    actions={<>{ctx.open && <Segmented options={['On air', 'Pinned']} value={ctx.follow} onChange={ctx.setFollow}/>}<Btn small onClick={() => ctx.setOpen(!ctx.open)}>{ctx.open ? '▾' : '▴'}</Btn></>}>
    {ctx.open && <Col grow scroll><InspectorBody key={ctx.item.id} op={ctx.op} item={ctx.item}/></Col>}
  </Box>;
}

export const BaseFooter = () => <ToolButtons/>;
