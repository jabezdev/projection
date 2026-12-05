import { useState, type ReactNode } from 'react';
import { Box, Btn, Check, Col, Grid, Hr, Img, Muted, Pop, Row, Spacer, Tabs, Tag, tallyClass } from '../../kit';
import { ItemMenu } from '../../blocks';
import { itemById, kindLabel, service, type Item, type Kind } from '../../data/service';
import { useOperator, type Operator } from '../../data/operator';
import { ArrangementEditor, partAt, partsOf, uniqueParts, type Part } from '../schedule-column/shell';
import { GraphicsRow, airTally, hasParts } from '../_schedule-r3/frame';
import { ApplyRow, Header, Shell, ToolBar, Words } from '../schedule-r4/parts';

export type Target = { itemId: string; start: number } | null;
type ListProps = { op: Operator; target: Target; onPick: (target: Target) => void };

const media = new Set<Kind>(['image', 'video', 'slides', 'capture']);
const worded = new Set<Kind>(['song', 'text', 'bible']);
const backgrounds = ['Worship loop', 'Sunrise', 'Particles', 'Waves', 'Still: cross', 'None'];
const icon: Record<Kind, string> = { song: '♫', text: 'Aa', bible: '†', image: '', video: '', audio: '◖))', slides: '', capture: '' };
const detail = (item: Item) => item.kind === 'song' ? `${new Set(partsOf(item).map(p => p.code)).size} parts, ${item.slides.length} slides`
  : item.notes?.join(', ') ?? `${kindLabel[item.kind]}${item.slides.length > 1 ? `, ${item.slides.length} slides` : ''}`;

function Thumb({ item, bg }: { item: Item; bg?: string }) {
  if (media.has(item.kind)) return <Img w={64} ratio="16 / 9" label={item.kind === 'video' ? '▶' : undefined}/>;
  if (bg && bg !== 'None') return <Img w={64} ratio="16 / 9" label={icon[item.kind]}/>;
  return <span className="wf-ph" style={{ width: 64, aspectRatio: '16 / 9', flexShrink: 0 }} title={kindLabel[item.kind]}>{icon[item.kind]}</span>;
}

function Background({ item }: { item: Item }) {
  const [bg, setBg] = useState(item.kind === 'song' ? 'Worship loop' : 'None');
  const [open, setOpen] = useState(false);
  const [everywhere, setEverywhere] = useState(false);
  return <span className="wf-pop">
    <span onClick={() => setOpen(!open)} title="Click to change the background" style={{ cursor: 'pointer' }}><Thumb item={item} bg={bg}/></span>
    {open && <div className="wf-pop-body" style={{ width: 320 }}>
      <Row center><b className="wf-grow">Background, {item.title}</b><Btn small onClick={() => setOpen(false)}>✕</Btn></Row>
      <Grid cols={3} gap={4}>{backgrounds.map(b => <Btn key={b} small wide on={b === bg} onClick={() => { setBg(b); setOpen(false); }}><Col grow gap={2}><Img ratio="16 / 9"/>{b}</Col></Btn>)}</Grid>
      <Row gap={4}><Btn small>Library…</Btn><Btn small>Import video…</Btn></Row>
      <Check label="Use for this song in every service" on={everywhere} onChange={setEverywhere}/>
    </div>}
  </span>;
}

function ItemLine({ op, item, target, onPick }: ListProps & { item: Item }) {
  const live = op.isOnAir(item.id);
  const sel = target?.itemId === item.id;
  const pick = () => onPick({ itemId: item.id, start: 0 });
  const show = () => op.cue(item.id, 0);
  return <Row center gap={4}>
    {worded.has(item.kind) ? <Background item={item}/> : <span onClick={pick} onDoubleClick={show} style={{ cursor: 'pointer' }}><Thumb item={item}/></span>}
    <button className={`wf-list-item wf-grow${live ? ' is-air' : sel ? ' is-sel' : ''}`} style={{ border: 'none' }} title="Click to edit, double-click to show" onClick={pick} onDoubleClick={show}>
      <Col grow gap={0}><span>{item.title}</span><Muted>{detail(item)}</Muted></Col>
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
        {hasParts(item) && <Row wrap gap={3} style={{ paddingLeft: 84 }}>{partsOf(item).map(p => <Key key={p.start} {...props} item={item} part={p}/>)}</Row>}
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

function QuickBar({ op, item, start, title, actions }: { op: Operator; item: Item; start: string; title: ReactNode; actions: ReactNode }) {
  const parts = uniqueParts(item);
  const [code, setCode] = useState(start);
  const part = parts.find(p => p.code === code) ?? parts[0];
  return <Box gap={4} title={title} actions={actions}>
    {parts.length > 1 && <Tabs tabs={parts.map(p => p.code)} active={code} onChange={setCode}/>}
    <Words key={`${item.id}-${code}`} text={part.text}/>
    <Row gap={4}>
      <Btn small kbd="Enter">Save</Btn>
      {item.kind === 'song' && <Pop label="Order…" small up><ArrangementEditor item={item}/></Pop>}
      {item.graphics && <Pop label={`✦ ${item.graphics.length}`} small up><GraphicsRow item={item}/></Pop>}
      <Spacer/><Btn small tally={airTally(op, item, part)} onClick={() => op.cue(item.id, part.start)}>Show</Btn><Btn small>Full editor ↗</Btn>
    </Row>
  </Box>;
}

export function Column() {
  const op = useOperator();
  const [target, setTarget] = useState<Target>(null);
  const item = target && itemById(target.itemId);
  return <Shell>
    <Header/>
    <List op={op} target={target} onPick={setTarget}/>
    {item && target
      ? <QuickBar key={`${item.id}-${target.start}`} op={op} item={item} start={partAt(item, target.start).code}
        title={<>✎ {item.title}</>} actions={<Btn small onClick={() => setTarget(null)}>✕ Back to live</Btn>}/>
      : <LiveFix op={op}/>}
    <ToolBar/>
  </Shell>;
}
