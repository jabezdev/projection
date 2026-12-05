import { Btn, Col, H, Muted, Row, Tag } from '../../kit';
import { ServiceMenu } from '../../blocks';
import { service } from '../../data/service';
import { Frame, ScheduleBar } from '../_schedule-r3/frame';

export const title = 'Week strip';
export const idea = 'A strip of service dates across the top switches services in one click; past, today and upcoming read left to right, with + for a new one.';

const dates = [['30 Nov', 'past'], ['7 Dec', 'today'], ['14 Dec', ''], ['21 Dec', '']];

function Header() {
  return <Col gap={4}>
    <Row gap={2}>
      <Btn small title="All services">☰</Btn>
      {dates.map(([d, when]) => <Btn key={d} small grow on={when === 'today'}>{when === 'past' ? `✓ ${d}` : d}</Btn>)}
      <Btn small title="New service">+</Btn>
    </Row>
    <Row center gap={4}><H>{service.title}</H><Tag>Today</Tag><span className="wf-grow"/><ServiceMenu/></Row>
    <Muted>{service.when}, {service.leader}</Muted>
    <ScheduleBar/>
  </Col>;
}

export default function Variant() {
  return <Frame Header={Header}/>;
}
