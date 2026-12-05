import { Btn, Col, Pop, Row, Tag } from '../kit';
import { service, kindLabel, type Item } from '../data/service';
import type { Operator } from '../data/operator';

export function ItemRow({ op, item, keys = true }: { op: Operator; item: Item; keys?: boolean }) {
  const live = op.isOnAir(item.id);
  const many = item.slides.length > 1;
  return <Col gap={2}>
    <Row center gap={4}>
      <button className={`wf-list-item wf-grow${live ? ' is-air' : ''}`} onClick={() => op.cue(item.id, 0)}>
        <Tag>{kindLabel[item.kind]}</Tag><span className="wf-grow">{item.title}</span>{live && <b>ON AIR</b>}
        {item.graphics && <Tag round>✦ {item.graphics.length}</Tag>}
      </button>
      <ItemMenu/>
    </Row>
    {keys && many && <Row wrap gap={2} style={{ paddingLeft: 12 }}>
      {item.slides.map((slide, i) => <Btn key={i} small tally={op.isOnAir(item.id, i) ? 'air' : op.isNext(item.id, i) && 'next'} onClick={() => op.cue(item.id, i)}>{slide.code || i + 1}</Btn>)}
    </Row>}
  </Col>;
}

export function ItemMenu() {
  return <Pop label="⋯" right>
    {['Edit for this service', 'Graphics for this service…', 'Insert after…', 'Move earlier', 'Move later', 'Duplicate', 'Remove from service'].map(a => <Btn key={a} small wide>{a}</Btn>)}
  </Pop>;
}

export function ScheduleList({ op, keys = true, gaps = false }: { op: Operator; keys?: boolean; gaps?: boolean }) {
  return <Col gap={8}>
    {service.sections.map(section => <Col key={section.id} gap={3}>
      <Row center gap={4}><b className="wf-grow">▾ {section.title}</b><ItemMenu/></Row>
      {section.items.map(item => <Col key={item.id} gap={3}>
        <ItemRow op={op} item={item} keys={keys}/>
        {gaps && <Btn small>+ Insert here</Btn>}
      </Col>)}
    </Col>)}
  </Col>;
}

export function ServiceHeader() {
  return <Row center gap={4}>
    <Pop label={<span>{service.title} ▾</span>}>
      <input className="wf-field" placeholder="Find a service…"/>
      <b className="wf-muted">Upcoming & today</b>
      <Btn small wide>7 Dec, Demo Sunday Service, Loaded</Btn>
      <Btn small wide>14 Dec, Sunday Service</Btn>
      <b className="wf-muted">Past services</b>
      <Btn small wide>30 Nov, Sunday Service</Btn>
      <Row gap={4}><Btn small>+ New service</Btn><Btn small>Templates</Btn><Btn small>Demo service</Btn></Row>
    </Pop>
    <ServiceMenu/>
  </Row>;
}

export function ServiceMenu() {
  return <Pop label="⋯" right>
    {['New service', 'Service details', 'Duplicate service', 'Save as template…', 'Manage templates…', 'End service…'].map(a => <Btn key={a} small wide>{a}</Btn>)}
  </Pop>;
}

export function AddItemMenu({ up }: { up?: boolean }) {
  return <Pop label="+ Add item" up={up}>
    <input className="wf-field" placeholder="Search songs, lyrics, and media…"/>
    {['Song', 'Text slides', 'Bible passage', 'Screen capture', 'Slides from PDF or images…', 'New song…', 'Import files…'].map(a => <Btn key={a} small wide>{a}</Btn>)}
  </Pop>;
}

export function ToolButtons({ vertical }: { vertical?: boolean }) {
  const Wrap = vertical ? Col : Row;
  return <Wrap gap={4} wrap>
    <Btn small>Library</Btn><Btn small kbd="Ctrl+B">Bible</Btn><Btn small>Themes</Btn><Btn small kbd="Ctrl+K">Search</Btn><Btn small>⚙ Settings</Btn>
  </Wrap>;
}
