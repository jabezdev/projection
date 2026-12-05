import { useState, type ReactNode } from 'react';
import { Box, Btn, Col, Field, Muted, Pop, Row, Screen, Spacer, Tag, type Tally } from '../../kit';
import { AddItemMenu, ServiceHeader, ToolButtons } from '../../blocks';
import { items, service, type Item } from '../../data/service';
import type { Operator } from '../../data/operator';

export type Part = { code: string; name: string; start: number; count: number; text: string };

export function partsOf(item: Item): Part[] {
  const parts: Part[] = [];
  item.slides.forEach((slide, i) => {
    const last = parts.at(-1);
    if (item.kind === 'song' && last?.code === slide.code) { last.count++; last.text += `\n${slide.text}`; }
    else parts.push({ code: slide.code || String(i + 1), name: slide.part, start: i, count: 1, text: slide.text });
  });
  return parts;
}

export const uniqueParts = (item: Item) => partsOf(item).filter((p, i, all) => all.findIndex(q => q.code === p.code) === i);
export const firstLine = (part: Part) => part.text.split('\n')[0];
export const arrangement = (item: Item) => item.kind === 'song' ? partsOf(item).map(p => p.code).join(' ') : item.slides.length > 1 ? `${item.slides.length} slides` : '';
export const onAirIndex = (op: Operator) => items.findIndex(i => i.id === op.onAir?.itemId);
export const distance = (op: Operator, item: Item) => items.indexOf(item) - onAirIndex(op);
export const partAt = (item: Item, index: number) => partsOf(item).find(p => within(p, index)) ?? partsOf(item)[0];

const within = (part: Part, index?: number) => index !== undefined && index >= part.start && index < part.start + part.count;

export function partTally(op: Operator, item: Item, part: Part): Tally {
  if (op.waiting?.itemId === item.id && within(part, op.waiting.index)) return 'sel';
  if (op.onAir?.itemId === item.id && within(part, op.onAir.index)) return 'air';
  return op.next?.itemId === item.id && within(part, op.next.index) && 'next';
}

export function Column({ children, extra }: { children: ReactNode; extra?: ReactNode }) {
  return <Screen>
    <Box grow title={<ServiceHeader/>}>
      <span className="wf-muted">{service.when}, {service.leader}</span>
      <Row center gap={4}>
        <b className="wf-grow">Schedule {items.length}</b>{extra}
        <Btn small title="Jump to on air">⌖</Btn><Btn small title="Undo (Ctrl+Z)">↶</Btn><AddItemMenu/>
        <Pop label="⋯" right small>{['Redo', 'New section', 'Collapse all', 'Expand all', 'Remove empty sections'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop>
      </Row>
      {children}
      <ToolButtons/>
    </Box>
  </Screen>;
}

export function PartKeys({ op, item }: { op: Operator; item: Item }) {
  return <Row wrap gap={2}>{partsOf(item).map(p => <Btn key={p.start} small tally={partTally(op, item, p)} title={p.name} onClick={() => op.cue(item.id, p.start)}>{p.code}</Btn>)}</Row>;
}

export function PartEditor({ part, onDone }: { part: Part; onDone?: () => void }) {
  const [text, setText] = useState(part.text);
  return <Col gap={4}>
    <Row center gap={4}><Tag>{part.code}</Tag><b className="wf-grow">{part.name}</b><Muted>this service only</Muted></Row>
    <Field area={Math.max(2, text.split('\n').length)} value={text} onChange={setText}/>
    <Row gap={4}><Btn small onClick={onDone}>Save</Btn><Btn small onClick={onDone}>Save to song too</Btn><Spacer/><Btn small onClick={onDone}>Cancel</Btn></Row>
  </Col>;
}

export function ArrangementEditor({ item }: { item: Item }) {
  const [order, setOrder] = useState(partsOf(item).map(p => p.code));
  return <Row wrap center gap={2}>
    {order.map((code, i) => <Btn key={i} small title="Drag to move, click × to drop" onClick={() => setOrder(order.filter((_, j) => j !== i))}>⠿ {code} ×</Btn>)}
    <Pop label="+ part" small>{uniqueParts(item).map(p => <Btn key={p.code} small wide onClick={() => setOrder([...order, p.code])}>{p.code}, {p.name}</Btn>)}</Pop>
  </Row>;
}
