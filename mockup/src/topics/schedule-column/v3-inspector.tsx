import { useState } from 'react';
import { Box, Btn, Col, Field, Muted, Note, Row, Segmented, Tag, tallyClass } from '../../kit';
import { ItemMenu } from '../../blocks';
import { items, kindLabel, service, type Item } from '../../data/service';
import { useOperator, type Operator } from '../../data/operator';
import { ArrangementEditor, Column, arrangement, distance, onAirIndex, partTally, uniqueParts } from './shell';

export const title = 'List + inspector';
export const idea = 'A tight running order on top; the bottom half inspects one item (the next one by default) with its arrangement and every part’s words open for editing before it goes live.';

function Inspector({ op, item }: { op: Operator; item: Item }) {
  const [words, setWords] = useState(() => Object.fromEntries(uniqueParts(item).map(p => [p.code, p.text])));
  return <Col gap={6}>
    <Row center gap={4}><Tag>{kindLabel[item.kind]}</Tag><Field grow value={item.title}/><ItemMenu/></Row>
    {item.kind === 'song' && <><Muted>Arrangement, this service</Muted><ArrangementEditor item={item}/></>}
    <Muted>Click a part to put it on air. Edits apply to this service.</Muted>
    {uniqueParts(item).map(p => <Row key={p.code} gap={4}>
      <Btn small tally={partTally(op, item, p)} onClick={() => op.cue(item.id, p.start)}>{p.code}</Btn>
      <Field grow area={2} value={words[p.code]} onChange={text => setWords({ ...words, [p.code]: text })}/>
    </Row>)}
    {item.graphics && <Row wrap gap={4}><Muted>Graphics</Muted>{item.graphics.map(g => <Tag key={g.id} round>✦ {g.label}</Tag>)}<Btn small>Edit…</Btn></Row>}
    <Row gap={4}><Btn small>Save</Btn><Btn small>Save to song too</Btn></Row>
  </Col>;
}

function Line({ op, item, inspected, onInspect }: { op: Operator; item: Item; inspected: boolean; onInspect: () => void }) {
  const d = distance(op, item);
  const tally = d === 0 ? 'air' : d === 1 ? 'next' : inspected && 'sel';
  return <Row center gap={4}>
    <button className={`wf-list-item wf-grow${tallyClass(tally)}`} onClick={() => op.cue(item.id, 0)}>
      <Muted>{items.indexOf(item) + 1}</Muted><span className="wf-grow">{d < 0 ? <Muted>{item.title}</Muted> : item.title}</span><Muted>{arrangement(item)}</Muted>
    </button>
    <Btn small tally={inspected && 'sel'} title="Inspect without cueing" onClick={onInspect}>›</Btn>
  </Row>;
}

export default function Variant() {
  const op = useOperator();
  const [follow, setFollow] = useState('Next');
  const [pinned, setPinned] = useState(items[0].id);
  const at = onAirIndex(op);
  const item = follow === 'Pinned' ? items.find(i => i.id === pinned)! : items[Math.min(items.length - 1, at + (follow === 'Next' ? 1 : 0))];
  return <Column>
    <Col grow scroll gap={6}>
      {service.sections.map(section => <Col key={section.id} gap={2}>
        <Row center><b className="wf-muted wf-grow">{section.title.toUpperCase()}</b><ItemMenu/></Row>
        {section.items.map(i => <Line key={i.id} op={op} item={i} inspected={i === item} onInspect={() => { setPinned(i.id); setFollow('Pinned'); }}/>)}
      </Col>)}
    </Col>
    <Box basis={420} title="Inspector" actions={<Segmented options={['Next', 'On air', 'Pinned']} value={follow} onChange={setFollow}/>}>
      <Col grow scroll><Inspector key={item.id} op={op} item={item}/></Col>
    </Box>
    <Note>Follows the next item, so a late change is fixed before it reaches the screen. › pins any item.</Note>
  </Column>;
}
