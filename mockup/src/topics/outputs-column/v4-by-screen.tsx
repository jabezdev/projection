import { Box, Col, Note, Row, Screen, Tag } from '../../kit';
import { ConfidencePreview, LayerKeys, MessageBlock, ProjectionKeys, ProjectionPreview, ScreenSwitch, TimerControls, TimerPresets, TimerReadout } from '../../blocks';
import { useOperator } from '../../data/operator';

export const title = 'Grouped by screen';
export const idea = 'Two cards, one per screen: what the audience sees (projection + its keys) and what the stage sees (confidence + timer + note), since the timer and note only show on confidence.';

export default function Variant() {
  const op = useOperator();
  return <Screen>
    <Box title={<span>Audience, Projection {op.frozen && <Tag>Frozen</Tag>}</span>} actions={<ScreenSwitch op={op} name="projection"/>}>
      <ProjectionPreview op={op}/>
      <Row gap={6}>
        <Col grow><ProjectionKeys op={op} big/></Col>
      </Row>
      <LayerKeys op={op}/>
    </Box>
    <Box grow title="Stage, Confidence" actions={<ScreenSwitch op={op} name="confidence"/>}>
      <Row gap={6}>
        <Col basis="55%"><ConfidencePreview op={op}/></Col>
        <Col grow gap={4}><TimerReadout op={op} size={30}/><TimerControls op={op}/></Col>
      </Row>
      <TimerPresets op={op}/>
      <MessageBlock op={op}/>
      <Note>The timer and note appear on the stage preview as you change them.</Note>
    </Box>
  </Screen>;
}
