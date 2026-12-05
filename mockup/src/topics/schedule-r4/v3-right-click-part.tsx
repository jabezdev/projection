import { useState } from 'react';
import { Box, Btn, Muted, Row, Tag } from '../../kit';
import { itemById, type Item } from '../../data/service';
import { useOperator } from '../../data/operator';
import type { Part } from '../schedule-column/shell';
import { ApplyRow, Header, QuickBar, RuledList, Shell, ToolBar, Words } from './parts';

export const title = 'Right-click a part';
export const idea = 'The bar stays a one-line hint until you right-click any part key: it opens on exactly that part’s words, Enter applies and it folds away with an Undo. Sync moves up beside the service name.';

export default function Variant() {
  const op = useOperator();
  const [target, setTarget] = useState<{ item: Item; part: Part } | null>(null);
  const [pinned, setPinned] = useState<string | null>(null);
  const [saved, setSaved] = useState<string | null>(null);
  const close = (what?: string) => { setTarget(null); setPinned(null); setSaved(what ?? null); };
  return <Shell>
    <Header status/>
    <RuledList op={op} cute inspected={pinned} onInspect={id => { setTarget(null); setPinned(id); }} onPartEdit={(item, part) => { setPinned(null); setTarget({ item, part }); }}/>
    {target && <Box gap={4} title={<>✎ {target.item.title} <Tag>{target.part.code}</Tag></>} actions={<Btn small onClick={() => close()}>✕</Btn>}>
      <Words key={`${target.item.id}-${target.part.start}`} text={target.part.text}/>
      <ApplyRow><Btn small onClick={() => close(`${target.item.title} ${target.part.code}`)}>✓</Btn></ApplyRow>
    </Box>}
    {pinned && <QuickBar key={pinned} op={op} item={itemById(pinned)} title={<>✎ {itemById(pinned).title} <Btn small onClick={() => close()}>✕</Btn></>}/>}
    {!target && !pinned && <Row center gap={4}>
      {saved ? <><Muted>✓ Fixed {saved}</Muted><Btn small onClick={() => setSaved(null)}>Undo</Btn></> : <Muted>Right-click a part key, or ✎ an item, to fix words.</Muted>}
    </Row>}
    <ToolBar status={false}/>
  </Shell>;
}
