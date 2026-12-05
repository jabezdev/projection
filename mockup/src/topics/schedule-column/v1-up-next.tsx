import { useState } from 'react';
import { Box, Btn, Col, Modal, Muted, Row, Tabs, Tag } from '../../kit';
import { ItemMenu } from '../../blocks';
import { items, kindLabel, service, type Item } from '../../data/service';
import { useOperator, type Operator } from '../../data/operator';
import { ArrangementEditor, Column, PartEditor, PartKeys, arrangement, distance, firstLine, onAirIndex, partAt, partsOf, uniqueParts } from './shell';

export const title = 'Up next card';
export const idea = 'A pinned On air / Next pair shows both items with their parts and first words; the schedule below shrinks to one line per item with its arrangement.';

function Deck({ op, item, next, onEdit }: { op: Operator; item: Item; next?: boolean; onEdit: () => void }) {
  const part = partAt(item, next ? 0 : op.onAir?.index ?? 0);
  const then = !next && op.next?.itemId === item.id && op.nextSlide;
  return <Box dashed={next} title={<>{next ? 'Next' : '● On air'}, {item.title}</>}
    actions={<><Btn small onClick={onEdit}>✎ Edit</Btn>{next && <Btn small onClick={() => op.cue(item.id, 0)}>Go ▸</Btn>}</>}>
    {partsOf(item).length > 1 && <PartKeys op={op} item={item}/>}
    <Muted>{next ? 'Starts' : part.name}: {firstLine(part)}</Muted>
    {then && <Muted>Then {then.part}: {then.text.split('\n')[0]}</Muted>}
  </Box>;
}

function Line({ op, item }: { op: Operator; item: Item }) {
  const d = distance(op, item);
  const tally = d === 0 ? ' is-air' : d === 1 ? ' is-next' : '';
  return <Row center gap={4}>
    <Muted>{items.indexOf(item) + 1}</Muted>
    <button className={`wf-list-item wf-grow${tally}`} onClick={() => op.cue(item.id, 0)}>
      <Tag>{kindLabel[item.kind]}</Tag>
      <span className="wf-grow">{d < 0 ? <Muted>✓ {item.title}</Muted> : item.title}</span>
      <Muted>{arrangement(item)}</Muted>
    </button>
    <ItemMenu/>
  </Row>;
}

function QuickEdit({ item, onClose }: { item: Item; onClose: () => void }) {
  const parts = uniqueParts(item);
  const [code, setCode] = useState(parts[0].code);
  const part = parts.find(p => p.code === code) ?? parts[0];
  return <Modal open title={`Edit for this service, ${item.title}`} onClose={onClose} w={410}>
    <b>Arrangement</b>
    <ArrangementEditor item={item}/>
    <b>Words</b>
    <Tabs tabs={parts.map(p => p.code)} active={code} onChange={setCode}/>
    <PartEditor key={code} part={part} onDone={onClose}/>
  </Modal>;
}

export default function Variant() {
  const op = useOperator();
  const [editing, setEditing] = useState<Item | null>(null);
  const at = onAirIndex(op);
  const now = items[at];
  const next = items[at + 1];
  return <Column>
    {now && <Deck op={op} item={now} onEdit={() => setEditing(now)}/>}
    {next && <Deck op={op} item={next} next onEdit={() => setEditing(next)}/>}
    <Col grow scroll gap={8}>
      {service.sections.map(section => <Col key={section.id} gap={2}>
        <Row center><b className="wf-muted wf-grow">{section.title.toUpperCase()}</b><ItemMenu/></Row>
        {section.items.map(item => <Line key={item.id} op={op} item={item}/>)}
      </Col>)}
    </Col>
    {editing && <QuickEdit item={editing} onClose={() => setEditing(null)}/>}
  </Column>;
}
