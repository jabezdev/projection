import { Box, Btn, Col, Row, Screen, Segmented, Spacer } from '../../kit';
import { AddItemMenu, ConfidencePreview, LayerKeys, MessageBlock, ProjectionKeys, ProjectionPreview, ScheduleList, ScreenSwitch, ServiceHeader, SlideStream, TimerBlock, ToolButtons, Transport } from '../../blocks';
import { useOperator } from '../../data/operator';
import { useState } from 'react';

export const title = 'Current layout';
export const idea = 'Today’s three columns: schedule | slide stream | projection, confidence, timer and notes.';

export default function Variant() {
  const op = useOperator();
  const [view, setView] = useState('Stream');
  return <Screen>
    <Row grow gap={0}>
      <Box basis={340} title={<ServiceHeader/>}>
        <span className="wf-muted">Sun 7 Dec, 10:00 AM, Pastor Ana</span>
        <Row center><b className="wf-grow">Schedule 18</b><AddItemMenu/><Btn small>⋯</Btn></Row>
        <Col grow scroll><ScheduleList op={op}/></Col>
        <ToolButtons/>
      </Box>
      <Box grow title="Slides" actions={<Segmented options={['Stream', 'Grid']} value={view} onChange={setView}/>}>
        <Col grow scroll><SlideStream op={op} cols={view === 'Grid' ? 4 : undefined}/></Col>
        <Transport op={op}/>
      </Box>
      <Box basis={480} title="Projection" actions={<ScreenSwitch op={op} name="projection"/>}>
        <Row gap={4}>
          <ProjectionKeys op={op} vertical/>
          <Col grow><ProjectionPreview op={op}/></Col>
          <LayerKeys op={op} vertical/>
        </Row>
        <Row center><b className="wf-grow">▾ CONFIDENCE</b><ScreenSwitch op={op} name="confidence"/></Row>
        <ConfidencePreview op={op}/>
        <Spacer/>
        <b>TIMER AND NOTES</b>
        <TimerBlock op={op}/>
        <MessageBlock op={op}/>
      </Box>
    </Row>
  </Screen>;
}
