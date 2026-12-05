import { Fragment, useEffect, useRef, useState, type ReactNode } from 'react';
import { Box, Btn, Col, Grid, Img, Muted, Row, Screen, Segmented, Tag, tallyClass, type Tally } from '../../kit';
import { Transport } from '../../blocks';
import { kindLabel, sectionOf, service, type Item, type Kind } from '../../data/service';
import { useOperator, type Operator } from '../../data/operator';
import { partsOf } from '../schedule-column/shell';
import { LineBtn, PartLabel } from '../_slide-cards/frame';

export const sections = service.sections;
export const media = new Set<Kind>(['image', 'video', 'audio', 'slides', 'capture']);
const icon: Record<Kind, string> = { song: '♫', text: 'Aa', bible: '†', image: '', video: '▶', audio: '♪', slides: '', capture: '▣' };

export const detail = (item: Item) => item.kind === 'song' ? `${partsOf(item).map(p => p.code).join(' ')}`
  : item.notes?.join(', ') ?? `${kindLabel[item.kind]}${item.slides.length > 1 ? `, ${item.slides.length} slides` : ''}`;

export function lineTally(op: Operator, item: Item, index: number): Tally {
  if (op.isWaiting(item.id, index)) return 'sel';
  if (op.isOnAir(item.id, index)) return 'air';
  return op.isNext(item.id, index) && 'next';
}

export function scrollTo(box: HTMLElement | null, target: Element | null | undefined, at = 0.3) {
  if (!box || !target) return;
  if (!box.clientHeight) return;
  const scale = box.getBoundingClientRect().height / box.clientHeight || 1;
  box.scrollTop += (target.getBoundingClientRect().top - box.getBoundingClientRect().top) / scale - box.clientHeight * at;
}

export function useStream(follow = true) {
  const op = useOperator();
  const [view, setView] = useState('Stream');
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!follow) return;
    const t = window.setTimeout(() => scrollTo(box.current, box.current?.querySelector('.is-air')), 150);
    return () => window.clearTimeout(t);
  }, [follow]);
  const liveSection = op.onAir ? sectionOf(op.onAir.itemId) : undefined;
  return { op, view, setView, grid: view === 'Grid', box, liveSection };
}
export type Stream = ReturnType<typeof useStream>;

export function Shell({ s, children, side, top }: { s: Stream; children: ReactNode; side?: ReactNode; top?: ReactNode }) {
  return <Screen>
    <Box grow style={{ padding: 0, gap: 0 }}>
      <Row center style={{ padding: '6px 10px', borderBottom: 'var(--line)' }}>
        <b className="wf-grow">SLIDES</b><Segmented options={['Stream', 'Grid']} value={s.view} onChange={s.setView}/>
      </Row>
      {top}
      <Row grow gap={0}>
        <div ref={s.box} className="wf-col wf-grow wf-scroll" style={{ gap: 0 }}>{children}<div style={{ height: 400, flexShrink: 0 }}/></div>
        {side}
      </Row>
      <div style={{ padding: 8, borderTop: 'var(--line)' }}><Transport op={s.op} compact/></div>
    </Box>
  </Screen>;
}

export function Thumb({ item, w = 48 }: { item: Item; w?: number }) {
  if (media.has(item.kind)) return <Img w={w} label={icon[item.kind] || undefined}/>;
  return <span className="wf-ph" style={{ width: w, aspectRatio: '16 / 9', flexShrink: 0 }}>{icon[item.kind]}</span>;
}

export function Headline({ item, w = 48, live, right }: { item: Item; w?: number; live?: boolean; right?: ReactNode }) {
  return <Row center gap={8}>
    <Thumb item={item} w={w}/>
    <Col grow gap={0}><b>{item.title}</b><Muted>{kindLabel[item.kind]}: {detail(item)}</Muted></Col>
    {live && <Tag round>● live</Tag>}{right}
  </Row>;
}

function Graphics({ op, item, index }: { op: Operator; item: Item; index: number }) {
  const here = item.graphics?.filter(g => g.under === index) ?? [];
  if (!here.length) return null;
  return <Row gap={4} style={{ padding: '3px 8px 3px 40px', borderBottom: '1px solid var(--ink)' }}>
    {here.map(g => <Btn key={g.id} small on={op.graphic === g.id} onClick={() => op.toggleGraphic(g.id)}>✦ {g.label}</Btn>)}
  </Row>;
}

function Tile({ op, item, index, code }: { op: Operator; item: Item; index: number; code: string }) {
  return <button className={`wf-btn${tallyClass(lineTally(op, item, index))}`} style={{ aspectRatio: '16 / 9', flexDirection: 'column', whiteSpace: 'pre-line', fontSize: 11, padding: 4 }}
    onClick={() => op.cue(item.id, index)}>
    <span style={{ alignSelf: 'flex-start', fontSize: 10 }}>{code}</span>{item.slides[index].text}
  </button>;
}

function MediaBody({ op, item }: { op: Operator; item: Item }) {
  const cue = (i: number) => () => op.cue(item.id, i);
  if (item.kind === 'slides') return <Grid cols={4} gap={6} style={{ padding: 8 }}>{item.slides.map((_, i) => <Img key={i} label={i + 1} tally={lineTally(op, item, i)} onClick={cue(i)}/>)}</Grid>;
  return <Row center gap={10} style={{ padding: 8 }}>
    <Img w={item.kind === 'image' ? 260 : 180} label={icon[item.kind] || undefined} tally={lineTally(op, item, 0)} onClick={cue(0)}/>
    {item.notes && <Row wrap gap={4}>{item.notes.map(n => <Tag key={n}>{n}</Tag>)}</Row>}
  </Row>;
}

type BodyProps = { op: Operator; item: Item; grid?: boolean; codes?: 'step' | 'part'; labels?: boolean };

export function Body({ op, item, grid, codes = 'step', labels = true }: BodyProps) {
  if (media.has(item.kind)) return <MediaBody op={op} item={item}/>;
  const parts = item.kind === 'song' ? partsOf(item) : [{ code: '', name: '', start: 0, count: item.slides.length }];
  const code = (i: number) => codes === 'step' ? String(i + 1) : item.slides[i].code;
  return <Col gap={0}>{parts.map(p => {
    const range = Array.from({ length: p.count }, (_, k) => p.start + k);
    return <Col key={p.start} gap={0}>
      {labels && p.name && <PartLabel>{p.name}</PartLabel>}
      {grid ? <Grid cols={3} gap={4} style={{ padding: 4 }}>{range.map(i => <Tile key={i} op={op} item={item} index={i} code={code(i)}/>)}</Grid>
        : range.map(i => <Fragment key={i}>
          <LineBtn code={code(i)} tally={lineTally(op, item, i)} onClick={() => op.cue(item.id, i)}>{item.slides[i].text}</LineBtn>
          <Graphics op={op} item={item} index={i}/>
        </Fragment>)}
    </Col>;
  })}</Col>;
}
