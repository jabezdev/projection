import { useState } from 'react';
import { Box, Btn, Col, Hr, Img, Muted, Row, Tag, tallyClass } from '../../kit';
import { ItemMenu } from '../../blocks';
import { itemById, kindLabel, service, type Item, type Kind } from '../../data/service';
import { useOperator, type Operator } from '../../data/operator';
import { partAt, partsOf, type Part } from '../schedule-column/shell';
import { airTally, hasParts } from '../_schedule-r3/frame';
import { ApplyRow, Header, QuickBar, Shell, ToolBar, Words } from '../schedule-r4/parts';

export type Target = { itemId: string; start: number } | null;
type ListProps = { op: Operator; target: Target; onPick: (target: Target) => void; big?: boolean };

const media = new Set<Kind>(['image', 'video', 'slides', 'capture']);
const icon: Record<Kind, string> = { song: '♫', text: 'Aa', bible: '†', image: '', video: '', audio: '◖))', slides: '', capture: '' };
const detail = (item: Item) => item.kind === 'song' ? `${new Set(partsOf(item).map(p => p.code)).size} parts, ${item.slides.length} slides`
  : item.notes?.join(', ') ?? `${kindLabel[item.kind]}${item.slides.length > 1 ? `, ${item.slides.length} slides` : ''}`;

function Thumb({ item, big }: { item: Item; big?: boolean }) {
  const w = big ? 64 : 44;
  if (media.has(item.kind)) return <Img w={w} ratio="16 / 9" label={item.kind === 'video' ? '▶' : undefined}/>;
  return <span className="wf-ph" style={{ width: w, aspectRatio: '16 / 9', flexShrink: 0 }} title={kindLabel[item.kind]}>{icon[item.kind]}</span>;
}

function ItemLine({ op, item, target, onPick, big }: ListProps & { item: Item }) {
  const live = op.isOnAir(item.id);
  const sel = target?.itemId === item.id;
  const pick = () => onPick({ itemId: item.id, start: 0 });
  const show = () => op.cue(item.id, 0);
  return <Row center gap={4}>
    <span onClick={pick} onDoubleClick={show} style={{ cursor: 'pointer' }}><Thumb item={item} big={big}/></span>
    <button className={`wf-list-item wf-grow${live ? ' is-air' : sel ? ' is-sel' : ''}`} style={{ border: 'none' }} title="Click to edit, double-click to show" onClick={pick} onDoubleClick={show}>
      <Col grow gap={0}><span>{item.title}</span>{big && <Muted>{detail(item)}</Muted>}</Col>
      {live && <Tag round>● live</Tag>}{item.graphics && <Tag round>✦ {item.graphics.length}</Tag>}
    </button>
    <ItemMenu/>
  </Row>;
}

function Key({ op, item, part, target, onPick }: ListProps & { item: Item; part: Part }) {
  const tally = airTally(op, item, part) || (target?.itemId === item.id && target.start === part.start && 'sel');
  return <button className={`wf-btn is-small${tallyClass(tally)}`} title={`${part.name}, click to edit, double-click to show`}
    onClick={() => onPick({ itemId: item.id, start: part.start })} onDoubleClick={() => op.cue(item.id, part.start)}>
    {part.code}{part.count > 1 && <Muted>{' •'.repeat(part.count)}</Muted>}
  </button>;
}

export function List(props: ListProps) {
  return <Col grow scroll gap={12}>
    {service.sections.map(section => <Box key={section.id} gap={4} style={{ padding: 6 }} title={<>{section.title} <Tag round>{section.items.length}</Tag></>} actions={<ItemMenu/>}>
      {section.items.map((item, i) => <Col key={item.id} gap={3}>
        {i > 0 && <Hr/>}
        <ItemLine {...props} item={item}/>
        {hasParts(item) && <Row wrap gap={3} style={{ paddingLeft: props.big ? 72 : 52 }}>{partsOf(item).map(p => <Key key={p.start} {...props} item={item} part={p}/>)}</Row>}
      </Col>)}
    </Box>)}
  </Col>;
}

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

export function Column({ big }: { big?: boolean }) {
  const op = useOperator();
  const [target, setTarget] = useState<Target>(null);
  const item = target && itemById(target.itemId);
  return <Shell>
    <Header/>
    <List op={op} target={target} onPick={setTarget} big={big}/>
    {item && target
      ? <QuickBar key={`${item.id}-${target.start}`} op={op} item={item} start={partAt(item, target.start).code}
        title={<>✎ {item.title} <Btn small onClick={() => setTarget(null)}>✕ back to live</Btn></>}/>
      : <LiveFix op={op}/>}
    <ToolBar/>
  </Shell>;
}
