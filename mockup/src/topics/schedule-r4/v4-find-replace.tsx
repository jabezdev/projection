import { useState } from 'react';
import { Box, Btn, Col, Field, Muted, Row, Segmented } from '../../kit';
import { itemById, items } from '../../data/service';
import { useOperator } from '../../data/operator';
import { Header, QuickBar, RuledList, Shell, ToolBar } from './parts';

export const title = 'Find and replace';
export const idea = 'Typos repeat (every chorus), so the bar can also find and replace across the item or the whole service in one Apply; the tool bar shrinks to one row to give the list more room.';

function Replace({ title }: { title: string }) {
  const [scope, setScope] = useState('This item');
  const [find, setFind] = useState('blesed');
  const [to, setTo] = useState('blessed');
  return <Col gap={4}>
    <Row gap={4}><Field grow placeholder="Find" value={find} onChange={setFind}/><Field grow placeholder="Replace with" value={to} onChange={setTo}/></Row>
    <Row center gap={4}><Segmented options={['This item', 'Service']} value={scope} onChange={setScope}/></Row>
    <Muted>{scope === 'This item' ? `2 matches in ${title}: V2, V2 (repeat)` : '3 matches: Morning Light V2 ×2, Here I Am V1'}</Muted>
    <Row gap={4}><Btn small kbd="Enter">Replace all</Btn><Btn small>+ songs too</Btn></Row>
  </Col>;
}

export default function Variant() {
  const op = useOperator();
  const [pinned, setPinned] = useState<string | null>(null);
  const [mode, setMode] = useState('Fix part');
  const item = pinned ? itemById(pinned) : op.onAirItem ?? items[0];
  const head = <Segmented options={['Fix part', 'Find & replace']} value={mode} onChange={setMode}/>;
  return <Shell>
    <Header/>
    <RuledList op={op} cute inspected={item.id} onInspect={setPinned}/>
    {mode === 'Fix part'
      ? <QuickBar key={item.id} op={op} item={item} title={<>{head} <Muted>{item.title}</Muted></>}/>
      : <Box gap={4} title={<>{head} <Muted>{item.title}</Muted></>}><Replace title={item.title}/></Box>}
    <ToolBar compact/>
  </Shell>;
}
