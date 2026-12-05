import { useState } from 'react';
import { Box, Btn, Col, Field, Grid, Muted, Row, Segmented, Tag, tallyClass } from '../../kit';
import { ItemMenu } from '../../blocks';
import { items, kindLabel, service, type Item } from '../../data/service';
import { useOperator, type Operator } from '../../data/operator';
import { Column, distance, firstLine, partTally, partsOf, type Part } from './shell';

export const title = 'Run / Edit switch';
export const idea = 'Every item shows its parts as word tiles, so the whole flow reads at a glance; one switch (E) turns the same column into an editor with fields, drag grips, × and insert gaps.';

function Tile({ op, item, part, edit }: { op: Operator; item: Item; part: Part; edit: boolean }) {
  const [text, setText] = useState(part.text);
  if (edit) return <Box style={{ padding: 4 }}>
    <Row center gap={4}><Muted>⠿</Muted><Tag>{part.code}</Tag><span className="wf-grow"/><Btn small title="Drop from this service">×</Btn></Row>
    <Field area={2} value={text} onChange={setText}/>
  </Box>;
  return <button className={`wf-list-item${tallyClass(partTally(op, item, part))}`} style={{ alignItems: 'flex-start', flexDirection: 'column', gap: 2 }} onClick={() => op.cue(item.id, part.start)}>
    <Tag>{part.code}</Tag><span>{item.kind === 'song' || item.slides.length > 1 ? firstLine(part) : kindLabel[item.kind]}</span>
  </button>;
}

function Lane({ op, item, edit }: { op: Operator; item: Item; edit: boolean }) {
  const d = distance(op, item);
  const label = d === 0 ? '● ON AIR' : d === 1 ? 'NEXT' : d > 1 ? `in ${d}` : '✓';
  return <Col gap={3}>
    <Row center gap={4}>
      {edit && <Muted>⠿</Muted>}
      <Tag>{label}</Tag>
      {edit ? <Field grow value={item.title}/> : <b className="wf-grow" onClick={() => op.cue(item.id, 0)} style={{ cursor: 'pointer' }}>{item.title}</b>}
      {item.graphics && <Tag round>✦ {item.graphics.length}</Tag>}
      <ItemMenu/>
    </Row>
    <Grid cols={2} gap={3}>
      {partsOf(item).map(p => <Tile key={p.start} op={op} item={item} part={p} edit={edit}/>)}
      {edit && item.kind === 'song' && <Btn small>+ part</Btn>}
    </Grid>
  </Col>;
}

export default function Variant() {
  const op = useOperator();
  const [mode, setMode] = useState('Run');
  const edit = mode === 'Edit';
  return <Column extra={<Segmented options={['Run', 'Edit']} value={mode} onChange={setMode}/>}>
    {edit && <Muted>Editing this service. Changes to the on-air item reach the screen on Save. Ctrl+Z undoes.</Muted>}
    <Col grow scroll gap={10}>
      {service.sections.map(section => <Col key={section.id} gap={6}>
        <Row center gap={4}>
          {edit ? <Field grow value={section.title}/> : <b className="wf-muted wf-grow">{section.title.toUpperCase()}</b>}
          <ItemMenu/>
        </Row>
        {section.items.map(item => <Col key={item.id} gap={4}>
          <Lane op={op} item={item} edit={edit}/>
          {edit && <Btn small>+ Insert here</Btn>}
        </Col>)}
      </Col>)}
      {edit && <Row gap={4}><Btn small>Save</Btn><Btn small>Done</Btn><Muted>{items.length} items</Muted></Row>}
    </Col>
  </Column>;
}
