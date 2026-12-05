import { useState } from 'react';
import { Box, Btn, Muted, Tag } from '../../kit';
import { itemById } from '../../data/service';
import { useOperator, type Operator } from '../../data/operator';
import { partAt } from '../schedule-column/shell';
import { ApplyRow, Header, QuickBar, RuledList, Shell, ToolBar, Words } from '../schedule-r4/parts';

export const title = 'Picked: fix what is live';
export const idea = 'A cuter, lighter list (kind glyphs, count pills, rules only between items), and the bar always holds the words on screen right now: spot a typo, type, Enter, done. ✎ on an item fixes another one instead.';

function LiveFix({ op }: { op: Operator }) {
  const cue = op.waiting ?? op.onAir;
  if (!cue) return <Box><Muted>Nothing on screen.</Muted></Box>;
  const item = itemById(cue.itemId);
  const part = partAt(item, cue.index);
  return <Box gap={4} title={<>✎ On screen now, {item.title} <Tag>{part.code}</Tag></>}>
    <Words key={`${item.id}-${part.start}`} text={part.text}/>
    <ApplyRow/>
  </Box>;
}

export default function Variant() {
  const op = useOperator();
  const [pinned, setPinned] = useState<string | null>(null);
  return <Shell>
    <Header/>
    <RuledList op={op} cute inspected={pinned} onInspect={id => setPinned(pinned === id ? null : id)}/>
    {pinned
      ? <QuickBar key={pinned} op={op} item={itemById(pinned)} title={<>✎ {itemById(pinned).title} <Btn small onClick={() => setPinned(null)}>✕ back to live</Btn></>}/>
      : <LiveFix op={op}/>}
    <ToolBar/>
  </Shell>;
}
