import { useState, type ReactNode } from 'react';
import { Box, Btn, Col, Field, Muted, Row, Segmented, Tag, tallyClass, type Tally } from '../../kit';
import { ItemMenu } from '../../blocks';
import { itemById, items, kindLabel, type Item } from '../../data/service';
import type { Operator } from '../../data/operator';
import { ArrangementEditor, Column, distance, onAirIndex, partTally, partsOf, uniqueParts, type Part } from '../schedule-column/shell';

export type Inspect = { id: string | null; open: (id: string) => void };

export const itemTally = (op: Operator, item: Item): Tally => distance(op, item) === 0 ? 'air' : distance(op, item) === 1 && 'next';
export const hasParts = (item: Item) => partsOf(item).length > 1;

function Inspector({ op, item }: { op: Operator; item: Item }) {
  const [words, setWords] = useState(() => Object.fromEntries(uniqueParts(item).map(p => [p.code, p.text])));
  return <Col gap={6}>
    <Row center gap={4}><Tag>{kindLabel[item.kind]}</Tag><Field grow value={item.title}/></Row>
    {item.kind === 'song' && <><Muted>Order, this service</Muted><ArrangementEditor item={item}/></>}
    {uniqueParts(item).map(p => <Row key={p.code} gap={4}>
      <Btn small tally={partTally(op, item, p)} onClick={() => op.cue(item.id, p.start)}>{p.code}</Btn>
      <Field grow area={2} value={words[p.code]} onChange={text => setWords({ ...words, [p.code]: text })}/>
    </Row>)}
    {item.graphics && <Row wrap gap={4}><Muted>Graphics</Muted>{item.graphics.map(g => <Tag key={g.id} round>✦ {g.label}</Tag>)}<Btn small>Edit…</Btn></Row>}
    <Row gap={4}><Btn small>Save</Btn><Btn small>Save to song too</Btn></Row>
  </Col>;
}

export function Workspace({ op, list }: { op: Operator; list: (inspect: Inspect) => ReactNode }) {
  const [follow, setFollow] = useState('Next');
  const [pinned, setPinned] = useState(items[0].id);
  const [open, setOpen] = useState(true);
  const at = onAirIndex(op);
  const item = follow === 'Pinned' ? itemById(pinned) : items[Math.min(items.length - 1, at + (follow === 'Next' ? 1 : 0))];
  const inspect: Inspect = { id: open ? item.id : null, open: id => { setPinned(id); setFollow('Pinned'); setOpen(true); } };
  return <Column>
    <Col grow scroll>{list(inspect)}</Col>
    <Box basis={open ? 330 : undefined} title={<>Inspector, {item.title}</>}
      actions={<>{open && <Segmented options={['Next', 'On air', 'Pinned']} value={follow} onChange={setFollow}/>}<Btn small onClick={() => setOpen(!open)}>{open ? '▾' : '▴'}</Btn></>}>
      {open && <Col grow scroll><Inspector key={item.id} op={op} item={item}/></Col>}
    </Box>
  </Column>;
}

export function ItemHead({ op, item, inspect, bare, prefix }: { op: Operator; item: Item; inspect: Inspect; bare?: boolean; prefix?: ReactNode }) {
  const tally = itemTally(op, item);
  return <Row center gap={4}>
    <button className={`wf-list-item wf-grow${tallyClass(tally)}`} style={bare ? { border: 'none' } : undefined} onClick={() => op.cue(item.id, 0)}>
      {prefix}<Tag>{kindLabel[item.kind]}</Tag><span className="wf-grow">{item.title}</span>
      {tally === 'air' && <b>ON AIR</b>}{tally === 'next' && <b>NEXT</b>}
      {item.graphics && <Tag round>✦ {item.graphics.length}</Tag>}
    </button>
    <Btn small tally={inspect.id === item.id && 'sel'} title="Open in the inspector" onClick={() => inspect.open(item.id)}>›</Btn>
    <ItemMenu/>
  </Row>;
}

export function PartKey({ op, item, part, grow, dots = true }: { op: Operator; item: Item; part: Part; grow?: boolean; dots?: boolean }) {
  return <Btn small grow={grow} tally={partTally(op, item, part)} title={`${part.name}, ${part.count} slide${part.count > 1 ? 's' : ''}`} onClick={() => op.cue(item.id, part.start)}>
    {part.code}{dots && part.count > 1 && <Muted>{' •'.repeat(part.count)}</Muted>}
  </Btn>;
}

export const PartKeys = ({ op, item }: { op: Operator; item: Item }) =>
  <Row wrap gap={3}>{partsOf(item).map(p => <PartKey key={p.start} op={op} item={item} part={p}/>)}</Row>;
