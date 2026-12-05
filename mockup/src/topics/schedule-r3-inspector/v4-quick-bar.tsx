import { useState } from 'react';
import { Box, Btn, Field, Pop, Row, Tabs } from '../../kit';
import { ArrangementEditor, uniqueParts } from '../schedule-column/shell';
import { Frame, GraphicsRow, airTally, type Ctx } from '../_schedule-r3/frame';
import type { Item } from '../../data/service';
import type { Operator } from '../../data/operator';

export const title = 'Quick bar';
export const idea = 'A short bar edits one part at a time: pick the part, fix the words, save. Order and graphics hide behind two small buttons, so the schedule keeps nearly the whole column.';

function PartWords({ text }: { text: string }) {
  const [words, setWords] = useState(text);
  return <Field area={3} value={words} onChange={setWords}/>;
}

function Body({ op, item }: { op: Operator; item: Item }) {
  const parts = uniqueParts(item);
  const [code, setCode] = useState(parts[0].code);
  const part = parts.find(p => p.code === code) ?? parts[0];
  return <>
    <Row center gap={4}><Tabs tabs={parts.map(p => p.code)} active={code} onChange={setCode}/><span className="wf-grow"/>
      <Btn small tally={airTally(op, item, part)} onClick={() => op.cue(item.id, part.start)}>Cue</Btn></Row>
    <PartWords key={code} text={part.text}/>
    <Row gap={4}>
      <Btn small>Save</Btn>
      <Pop label="Order…" small up>{<ArrangementEditor item={item}/>}</Pop>
      {item.graphics && <Pop label={`✦ ${item.graphics.length}`} small up><GraphicsRow item={item}/></Pop>}
      <span className="wf-grow"/><Btn small>Full editor ↗</Btn>
    </Row>
  </>;
}

function Inspector({ ctx }: { ctx: Ctx }) {
  return <Box title={<>✎ {ctx.item.title}</>} actions={<Btn small onClick={() => ctx.setOpen(!ctx.open)}>{ctx.open ? '▾' : '▴'}</Btn>}>
    {ctx.open && <Body key={ctx.item.id} op={ctx.op} item={ctx.item}/>}
  </Box>;
}

export default function Variant() {
  return <Frame Inspector={Inspector}/>;
}
