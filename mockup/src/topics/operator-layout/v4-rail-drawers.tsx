import { useState } from 'react';
import { Box, Btn, Col, Row, Screen, Spacer } from '../../kit';
import { ConfidencePreview, LayerKeys, MessageBlock, ProjectionKeys, ProjectionPreview, ScheduleList, ScreenSwitch, ServiceHeader, SlideStream, TimerBlock, Transport } from '../../blocks';
import { useOperator } from '../../data/operator';

export const title = 'Icon rail and drawers';
export const idea = 'A thin icon rail opens one drawer at a time (Schedule, Library, Bible, Stage, Settings). Slides get the full width; outputs and keys are a fixed top strip.';

const drawers = ['Schedule', 'Library', 'Bible', 'Stage', 'Themes', 'Settings'];

export default function Variant() {
  const op = useOperator();
  const [open, setOpen] = useState<string | null>('Schedule');
  return <Screen>
    <Box>
      <Row center gap={8}>
        <ServiceHeader/>
        <Spacer/>
        <ProjectionPreview op={op} w={260}/>
        <ConfidencePreview op={op} w={220}/>
        <Col gap={4}><ProjectionKeys op={op}/><LayerKeys op={op}/></Col>
        <Col gap={4}><Row center gap={4}>Proj <ScreenSwitch op={op} name="projection"/></Row><Row center gap={4}>Conf <ScreenSwitch op={op} name="confidence"/></Row></Col>
      </Row>
    </Box>
    <Row grow gap={0}>
      <Col basis={64} gap={2} style={{ borderRight: '1.5px solid #111', padding: 4 }}>
        {drawers.map(d => <Btn key={d} small on={open === d} onClick={() => setOpen(open === d ? null : d)}>{d.slice(0, 5)}</Btn>)}
      </Col>
      {open && <Box basis={340} title={open} actions={<Btn small onClick={() => setOpen(null)}>✕</Btn>}>
        <Col grow scroll>
          {open === 'Schedule' && <ScheduleList op={op}/>}
          {open === 'Stage' && <Col gap={8}><TimerBlock op={op}/><MessageBlock op={op}/></Col>}
          {!['Schedule', 'Stage'].includes(open) && <span className="wf-muted">{open} drawer</span>}
        </Col>
      </Box>}
      <Box grow title="Slides"><Col grow scroll><SlideStream op={op} cols={open ? 3 : 4}/></Col><Transport op={op} compact/></Box>
    </Row>
  </Screen>;
}
