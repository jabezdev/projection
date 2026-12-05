import { Btn, Col, Muted, Pop, Row, Slider } from '../../kit';
import { ServiceMenu } from '../../blocks';
import { items, sectionOf, service } from '../../data/service';
import { onAirIndex } from '../schedule-column/shell';
import { Frame, ScheduleBar, type Ctx } from '../_schedule-r3/frame';

export const title = 'One line + progress';
export const idea = 'Service name and date share one dropdown line; under it a progress bar says where the service is (item 4 of 13, which section, time left), so the header earns its space during Live.';

function Header({ ctx }: { ctx: Ctx }) {
  const at = onAirIndex(ctx.op);
  return <Col gap={4}>
    <Row center gap={4}>
      <Pop label={<b>{service.title}, Sun 7 Dec ▾</b>}>
        <input className="wf-field" placeholder="Find a service…"/>
        {['14 Dec, Sunday Service', '30 Nov, Sunday Service'].map(s => <Btn key={s} small wide>{s}</Btn>)}
        <Row gap={4}><Btn small>+ New service</Btn><Btn small>Templates</Btn></Row>
      </Pop>
      <span className="wf-grow"/><ServiceMenu/>
    </Row>
    <Row center gap={6}><Muted>{at + 1} of {items.length}, {sectionOf(items[at].id)?.title}</Muted><Slider grow value={((at + 1) / items.length) * 100}/><Muted>~42 min left</Muted></Row>
    <ScheduleBar><Muted>10:00 AM, {service.leader}</Muted><span className="wf-grow"/></ScheduleBar>
  </Col>;
}

export default function Variant() {
  return <Frame Header={Header}/>;
}
