import { useState } from 'react';
import { Box, Col, Row, Screen, Tabs, Tag } from '../../kit';
import { ConfidencePreview, LayerKeys, MessageBlock, ProjectionKeys, ProjectionPreview, ScreenSwitch, TimerControls, TimerPresets, TimerReadout } from '../../blocks';
import { useOperator } from '../../data/operator';

export const title = 'Tabs under projection';
export const idea = 'Projection gets the full width with big keys underneath. Confidence, Timer and Notes share one tabbed panel; the timer and a “note shown” mark stay visible on the tab row.';

export default function Variant() {
  const op = useOperator();
  const [tab, setTab] = useState(0);
  const tabs = ['Confidence', 'Timer', op.message.shown ? 'Notes ●' : 'Notes'];
  return <Screen>
    <Box>
      <Row center gap={6}><b className="wf-grow">PROJECTION {op.frozen && <Tag>Frozen</Tag>}</b><ScreenSwitch op={op} name="projection"/></Row>
      <ProjectionPreview op={op}/>
      <ProjectionKeys op={op} big/>
      <LayerKeys op={op}/>
    </Box>
    <Box grow flat>
      <Row center gap={6}><Col grow><Tabs tabs={tabs} active={tabs[tab]} onChange={t => setTab(tabs.indexOf(t))}/></Col><TimerReadout op={op} size={16}/></Row>
      <Col grow gap={8} style={{ padding: 8 }}>
        {tab === 0 && <><Row center><span className="wf-grow">Stage screen</span><ScreenSwitch op={op} name="confidence"/></Row><ConfidencePreview op={op}/></>}
        {tab === 1 && <><Row center gap={6}><span className="wf-grow"><TimerReadout op={op} size={36}/></span><TimerControls op={op}/></Row><TimerPresets op={op}/></>}
        {tab === 2 && <MessageBlock op={op}/>}
      </Col>
    </Box>
  </Screen>;
}
