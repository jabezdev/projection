import { useState } from 'react';
import { Btn, Muted } from '../../kit';
import { itemById, items } from '../../data/service';
import { useOperator } from '../../data/operator';
import { Header, QuickBar, RuledList, Shell, ToolBar } from './parts';

export const title = 'Picks combined';
export const idea = 'Exactly the round 3 picks together: one-line header without the progress bar, section boxes with ruled rows, the quick bar (on-air item, or the one opened with ✎), and the tool bar with status.';

export default function Variant() {
  const op = useOperator();
  const [pinned, setPinned] = useState<string | null>(null);
  const item = pinned ? itemById(pinned) : op.onAirItem ?? items[0];
  return <Shell>
    <Header/>
    <RuledList op={op} inspected={item.id} onInspect={setPinned}/>
    <QuickBar key={item.id} op={op} item={item}
      title={<>✎ {item.title} <Muted>{pinned ? 'pinned' : 'on air'}</Muted>{pinned && <Btn small onClick={() => setPinned(null)}>✕</Btn>}</>}/>
    <ToolBar/>
  </Shell>;
}
