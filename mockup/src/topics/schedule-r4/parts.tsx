import { useState, type ReactNode } from 'react';
import { Box, Btn, Col, Field, Grid, Hr, Muted, Pop, Row, Screen, Spacer, Tabs, Tag, tallyClass } from '../../kit';
import { ItemMenu, ServiceMenu } from '../../blocks';
import { kindLabel, service, type Item, type Kind } from '../../data/service';
import type { Operator } from '../../data/operator';
import { ArrangementEditor, partsOf, uniqueParts, type Part } from '../schedule-column/shell';
import { GraphicsRow, ScheduleBar, airTally, hasParts } from '../_schedule-r3/frame';

export type ListProps = { op: Operator; inspected?: string | null; onInspect: (id: string) => void; onPartEdit?: (item: Item, part: Part) => void; cute?: boolean };

export const Shell = ({ children }: { children: ReactNode }) => <Screen><Box grow>{children}</Box></Screen>;

export function Header({ status }: { status?: boolean }) {
  return <Col gap={4}>
    <Row center gap={4}>
      <Pop label={<b>{service.title}, Sun 7 Dec ▾</b>}>
        <input className="wf-field" placeholder="Find a service…"/>
        {['14 Dec, Sunday Service', '30 Nov, Sunday Service'].map(s => <Btn key={s} small wide>{s}</Btn>)}
        <Row gap={4}><Btn small>+ New service</Btn><Btn small>Templates</Btn></Row>
      </Pop>
      <Spacer/>{status && <Muted>● Synced</Muted>}<ServiceMenu/>
    </Row>
    <ScheduleBar><Muted>10:00 AM, {service.leader}</Muted><Spacer/></ScheduleBar>
  </Col>;
}

const glyph: Record<Kind, string> = { song: '♪', text: '¶', bible: '✚', image: '▣', video: '▶', audio: '♫', slides: '▤', capture: '⧉' };

function Head({ op, item, inspected, onInspect, cute }: ListProps & { item: Item }) {
  const live = op.isOnAir(item.id);
  return <Row center gap={4}>
    <button className={`wf-list-item wf-grow${live ? ' is-air' : ''}`} style={{ border: 'none' }} onClick={() => op.cue(item.id, 0)}>
      {cute ? <span title={kindLabel[item.kind]}>{glyph[item.kind]}</span> : <Tag>{kindLabel[item.kind]}</Tag>}
      <span className="wf-grow">{item.title}</span>
      {live && (cute ? <Tag round>● live</Tag> : <b>ON AIR</b>)}
      {item.graphics && <Tag round>✦ {item.graphics.length}</Tag>}
    </button>
    <Btn small tally={inspected === item.id && 'sel'} title="Open in the quick bar" onClick={() => onInspect(item.id)}>✎</Btn>
    <ItemMenu/>
  </Row>;
}

function Key({ op, item, part, onPartEdit }: { op: Operator; item: Item; part: Part; onPartEdit?: ListProps['onPartEdit'] }) {
  return <button className={`wf-btn is-small${tallyClass(airTally(op, item, part))}`} title={`${part.name}${onPartEdit ? ', right-click to fix words' : ''}`}
    onClick={() => op.cue(item.id, part.start)} onContextMenu={e => { if (!onPartEdit) return; e.preventDefault(); onPartEdit(item, part); }}>
    {part.code}{part.count > 1 && <Muted>{' •'.repeat(part.count)}</Muted>}
  </button>;
}

export function RuledList(props: ListProps) {
  const { op, cute, onPartEdit } = props;
  return <Col grow scroll gap={cute ? 12 : 10}>
    {service.sections.map(section => <Box key={section.id} gap={4} style={cute ? { padding: 6 } : undefined}
      title={cute ? <>{section.title} <Tag round>{section.items.length}</Tag></> : <>▾ {section.title} <Muted>{section.items.length}</Muted></>} actions={<ItemMenu/>}>
      {!cute && <Hr/>}
      {section.items.map((item, i) => <Col key={item.id} gap={3}>
        {cute && i > 0 && <Hr/>}
        <Head {...props} item={item}/>
        {hasParts(item) && (cute
          ? <Row wrap gap={3} style={{ paddingLeft: 26 }}>{partsOf(item).map(p => <Key key={p.start} op={op} item={item} part={p} onPartEdit={onPartEdit}/>)}</Row>
          : <Box dashed style={{ padding: 4, marginLeft: 12 }}><Row wrap gap={3}>{partsOf(item).map(p => <Key key={p.start} op={op} item={item} part={p} onPartEdit={onPartEdit}/>)}</Row></Box>)}
        {!cute && <Hr/>}
      </Col>)}
    </Box>)}
  </Col>;
}

export function Words({ text, area = 3 }: { text: string; area?: number }) {
  const [words, setWords] = useState(text);
  return <Field area={area} value={words} onChange={setWords}/>;
}

export function ApplyRow({ children }: { children?: ReactNode }) {
  return <Row center gap={4}><Btn small kbd="Enter">Apply</Btn><Btn small kbd="Ctrl+Enter">+ song</Btn>{children}<Spacer/><Muted>Esc reverts</Muted></Row>;
}

export function QuickBar({ op, item, start, title }: { op: Operator; item: Item; start?: string; title: ReactNode }) {
  const parts = uniqueParts(item);
  const [code, setCode] = useState(start ?? parts[0].code);
  const part = parts.find(p => p.code === code) ?? parts[0];
  return <Box gap={4} title={title}>
    {parts.length > 1 && <Tabs tabs={parts.map(p => p.code)} active={code} onChange={setCode}/>}
    <Words key={`${item.id}-${code}`} text={part.text}/>
    <Row gap={4}>
      <Btn small kbd="Enter">Save</Btn>
      {item.kind === 'song' && <Pop label="Order…" small up><ArrangementEditor item={item}/></Pop>}
      {item.graphics && <Pop label={`✦ ${item.graphics.length}`} small up><GraphicsRow item={item}/></Pop>}
      <Spacer/><Btn small tally={airTally(op, item, part)} onClick={() => op.cue(item.id, part.start)}>Cue</Btn><Btn small>Full editor ↗</Btn>
    </Row>
  </Box>;
}

const tools: [string, string, string][] = [['▤', 'Library', 'Ctrl+L'], ['✚', 'Bible', 'Ctrl+B'], ['◐', 'Themes', ''], ['⌕', 'Search', 'Ctrl+K'], ['⚙', 'Settings', 'Ctrl+,']];

export function ToolBar({ compact, status = true }: { compact?: boolean; status?: boolean }) {
  return <Col gap={4}>
    {status && <Row center gap={4}><Muted>● Synced 2 min ago</Muted><Spacer/><Muted>PALTO 0.12</Muted></Row>}
    <Grid cols={5} gap={3}>{tools.map(([g, label, key]) => compact
      ? <Btn key={label} small title={key ? `${label} (${key})` : label}>{g} {label}</Btn>
      : <Btn key={label} big kbd={key || undefined}><span>{g}</span>{label}</Btn>)}</Grid>
  </Col>;
}
