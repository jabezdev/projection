import { Box, Btn, Col, Field, Muted, Row } from '../../kit';
import { ServiceHeader } from '../../blocks';
import { service } from '../../data/service';
import { Frame, ScheduleBar } from '../_schedule-r3/frame';
import { useState } from 'react';

export const title = 'Service card';
export const idea = 'The service is its own box, like the sections below it; ✎ flips it in place to edit name, date, leader and notes without a dialog.';

function Header() {
  const [edit, setEdit] = useState(false);
  return <Col gap={6}>
    <Box gap={4} title={<ServiceHeader/>} actions={<Btn small on={edit} onClick={() => setEdit(!edit)}>✎</Btn>}>
      {edit
        ? <><Field label="Name" value={service.title}/><Row gap={4}><Field grow label="Date and time" value={service.when}/><Field grow label="Leader" value={service.leader}/></Row><Field label="Notes" area={2} value="Communion Sunday"/><Btn small onClick={() => setEdit(false)}>Done</Btn></>
        : <><Muted>{service.when}, {service.leader}</Muted><Muted>Notes: Communion Sunday</Muted></>}
    </Box>
    <ScheduleBar/>
  </Col>;
}

export default function Variant() {
  return <Frame Header={Header}/>;
}
