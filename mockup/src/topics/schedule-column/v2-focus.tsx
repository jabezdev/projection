import { useState } from 'react';
import { Box, Btn, Col, Muted, Row, Tag, tallyClass } from '../../kit';
import { ItemMenu } from '../../blocks';
import { kindLabel, service, type Item } from '../../data/service';
import { useOperator, type Operator } from '../../data/operator';
import { Column, PartEditor, arrangement, distance, firstLine, partTally, partsOf } from './shell';

export const title = 'Focus on now';
export const idea = 'Only the on-air and next items open up, one row per part with its first line and a ✎ to fix the words in place; done items fold away and later items stay one line until peeked.';

function Open({ op, item, label }: { op: Operator; item: Item; label: string }) {
  const [editing, setEditing] = useState<number | null>(null);
  return <Box dashed={label !== '● On air'} title={<>{label}, {item.title}</>} actions={<ItemMenu/>}>
    <Col gap={2}>
      {partsOf(item).map(p => editing === p.start
        ? <Box key={p.start}><PartEditor part={p} onDone={() => setEditing(null)}/></Box>
        : <Row key={p.start} center gap={4}>
          <button className={`wf-list-item wf-grow${tallyClass(partTally(op, item, p))}`} onClick={() => op.cue(item.id, p.start)}>
            <Tag>{p.code}</Tag><span className="wf-grow">{firstLine(p)}</span>
          </button>
          <Btn small title="Edit words for this service" onClick={() => setEditing(p.start)}>✎</Btn>
        </Row>)}
    </Col>
  </Box>;
}

function Closed({ op, item, onPeek }: { op: Operator; item: Item; onPeek: () => void }) {
  return <Row center gap={4}>
    <button className="wf-list-item wf-grow" onClick={() => op.cue(item.id, 0)}>
      <Tag>{kindLabel[item.kind]}</Tag><span className="wf-grow">{item.title}</span><Muted>{arrangement(item)}</Muted>
    </button>
    <Btn small title="Peek without cueing" onClick={onPeek}>▸</Btn>
  </Row>;
}

export default function Variant() {
  const op = useOperator();
  const [showDone, setShowDone] = useState(false);
  const [peek, setPeek] = useState<string | null>(null);
  const done = service.sections.flatMap(s => s.items).filter(i => distance(op, i) < 0).length;
  return <Column>
    <Col grow scroll gap={6}>
      <Btn small wide onClick={() => setShowDone(!showDone)}>✓ {done} done, {showDone ? 'hide' : 'show'}</Btn>
      {service.sections.map(section => {
        const shown = section.items.filter(i => showDone || distance(op, i) >= 0);
        if (!shown.length) return null;
        return <Col key={section.id} gap={3}>
          <Row center><b className="wf-muted wf-grow">{section.title.toUpperCase()}</b><ItemMenu/></Row>
          {shown.map(item => {
            const d = distance(op, item);
            if (d === 0) return <Open key={item.id} op={op} item={item} label="● On air"/>;
            if (d === 1) return <Open key={item.id} op={op} item={item} label="Next"/>;
            if (peek === item.id) return <Col key={item.id} gap={2}><Open op={op} item={item} label="Peek"/><Btn small onClick={() => setPeek(null)}>▴ Close</Btn></Col>;
            return <Closed key={item.id} op={op} item={item} onPeek={() => setPeek(item.id)}/>;
          })}
        </Col>;
      })}
    </Col>
  </Column>;
}
