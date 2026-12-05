import { Btn, Col, Grid, Img, Row, Tag, type Tally } from '../kit';
import { service, kindLabel, type Item } from '../data/service';
import type { Operator } from '../data/operator';

const media = new Set(['image', 'video', 'audio', 'capture', 'slides']);

function tallyOf(op: Operator, item: Item, index: number): Tally {
  if (op.isWaiting(item.id, index)) return 'sel';
  if (op.isOnAir(item.id, index)) return 'air';
  return op.isNext(item.id, index) && 'next';
}

function SlideTile({ op, item, index, tile }: { op: Operator; item: Item; index: number; tile?: boolean }) {
  const slide = item.slides[index];
  const tally = tallyOf(op, item, index);
  if (media.has(item.kind)) return <Img label={`${kindLabel[item.kind]} ${item.slides.length > 1 ? index + 1 : ''}`} w={tile ? undefined : 180} tally={tally} onClick={() => op.cue(item.id, index)}/>;
  return <button className={`wf-list-item${tally ? ` is-${tally}` : ''}`} style={{ alignItems: 'flex-start' }} onClick={() => op.cue(item.id, index)}>
    {slide.code && <Tag>{slide.code}</Tag>}<span style={{ whiteSpace: 'pre-line' }}>{slide.text}</span>
  </button>;
}

function Graphics({ op, item, index }: { op: Operator; item: Item; index: number }) {
  const here = item.graphics?.filter(g => g.under === index) ?? [];
  if (!here.length) return null;
  return <Row gap={4} style={{ paddingLeft: 24 }}>{here.map(g => <Btn key={g.id} small on={op.graphic === g.id} onClick={() => op.toggleGraphic(g.id)}>✦ {g.label}{op.graphic === g.id && ', on air'}</Btn>)}</Row>;
}

export function ItemSlides({ op, item, cols }: { op: Operator; item: Item; cols?: number }) {
  if (cols) return <Grid cols={cols} gap={4}>{item.slides.map((_, i) => <SlideTile key={i} op={op} item={item} index={i} tile/>)}</Grid>;
  if (media.has(item.kind)) return <Row wrap gap={4}>{item.slides.map((_, i) => <SlideTile key={i} op={op} item={item} index={i}/>)}</Row>;
  return <Col gap={2}>{item.slides.map((_, i) => <Col key={i} gap={2}><SlideTile op={op} item={item} index={i}/><Graphics op={op} item={item} index={i}/></Col>)}</Col>;
}

export function SlideStream({ op, cols, only }: { op: Operator; cols?: number; only?: string }) {
  const sections = service.sections.map(s => ({ ...s, items: s.items.filter(i => !only || i.id === only) })).filter(s => s.items.length);
  return <Col gap={10}>
    {sections.map(section => <Col key={section.id} gap={4}>
      <b className="wf-muted">{section.title.toUpperCase()}</b>
      {section.items.map(item => <Col key={item.id} gap={4}>
        <Row center gap={4}><b>{item.title}</b>{item.notes?.map(n => <Tag key={n}>{n}</Tag>)}</Row>
        <ItemSlides op={op} item={item} cols={cols}/>
      </Col>)}
    </Col>)}
  </Col>;
}
