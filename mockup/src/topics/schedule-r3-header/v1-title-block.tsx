import { Btn, Col, H, Muted, Row } from '../../kit';
import { ServiceHeader } from '../../blocks';
import { service } from '../../data/service';
import { Frame, ScheduleBar } from '../_schedule-r3/frame';

export const title = 'Title block';
export const idea = 'The service name is a big heading with date and leader under it; ‹ › step to the previous or next service, and the switcher sits beside them.';

function Header() {
  return <Col gap={4}>
    <Row center gap={4}><Btn small title="Previous service">‹</Btn><Col grow gap={0}><H>{service.title}</H><Muted>{service.when}, {service.leader}</Muted></Col><Btn small title="Next service">›</Btn></Row>
    <Row center gap={4}><ServiceHeader/></Row>
    <ScheduleBar/>
  </Col>;
}

export default function Variant() {
  return <Frame Header={Header}/>;
}
