import { useState } from 'react';
import { Box, Col, Row, Screen, Spacer, Tag } from '../../kit';
import { ConfidencePreview, LayerKeys, MessageBlock, ProjectionKeys, ProjectionPreview, ScreenSwitch, TimerControls, TimerPresets, TimerReadout } from '../../blocks';
import { useOperator } from '../../data/operator';

export const title = 'Current column';
export const idea = 'Today: projection keys | preview | layers, a collapsible confidence preview under it, then Timer and notes at the bottom.';

export default function Variant() {
  const op = useOperator();
  const [confidence, setConfidence] = useState(true);
  return <Screen>
    <Box grow>
      <Row center gap={6}><b className="wf-grow">PROJECTION {op.frozen && <Tag>Frozen</Tag>} {op.display !== 'live' && <Tag>{op.display}</Tag>}</b><ScreenSwitch op={op} name="projection"/></Row>
      <Row gap={4}>
        <ProjectionKeys op={op} vertical/>
        <Col grow><ProjectionPreview op={op}/></Col>
        <LayerKeys op={op} vertical/>
      </Row>
      <hr className="wf-hr"/>
      <Row center gap={6}><b className="wf-grow" style={{ cursor: 'pointer' }} onClick={() => setConfidence(!confidence)}>{confidence ? '▾' : '▸'} CONFIDENCE</b><ScreenSwitch op={op} name="confidence"/></Row>
      {confidence && <ConfidencePreview op={op}/>}
      <Spacer/>
      <Row center gap={6}><b className="wf-grow">TIMER AND NOTES</b><TimerControls op={op}/><TimerReadout op={op}/></Row>
      <TimerPresets op={op}/>
      <MessageBlock op={op}/>
    </Box>
  </Screen>;
}
