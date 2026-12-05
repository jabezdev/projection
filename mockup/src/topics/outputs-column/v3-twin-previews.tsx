import { Box, Btn, Col, Note, Row, Screen, Tag } from '../../kit';
import { ConfidencePreview, LayerKeys, MessageBlock, ProjectionKeys, ProjectionPreview, ScreenSwitch, TimerBlock } from '../../blocks';
import { useOperator } from '../../data/operator';

export const title = 'Twin previews';
export const idea = 'Projection and confidence previews side by side at half size, which frees half the column for a roomy timer and stage notes with one-tap quick notes.';

const quick = ['Wrap up', '2 more minutes', 'Slow down', 'Mic check', 'Repeat chorus'];

export default function Variant() {
  const op = useOperator();
  return <Screen>
    <Box>
      <Row gap={6}>
        <Col grow gap={4}><Row center><b className="wf-grow">PROJECTION</b><ScreenSwitch op={op} name="projection"/></Row><ProjectionPreview op={op}/></Col>
        <Col grow gap={4}><Row center><b className="wf-grow">CONFIDENCE</b><ScreenSwitch op={op} name="confidence"/></Row><ConfidencePreview op={op}/></Col>
      </Row>
      <Row gap={4}>{op.frozen && <Tag>Frozen</Tag>}{op.display !== 'live' && <Tag>{op.display}</Tag>}</Row>
      <ProjectionKeys op={op}/>
      <LayerKeys op={op}/>
    </Box>
    <Box grow title="Timer and notes">
      <TimerBlock op={op}/>
      <hr className="wf-hr"/>
      <MessageBlock op={op}/>
      <Row wrap gap={4}>{quick.map(q => <Btn key={q} small onClick={() => op.setMessageText(q)}>{q}</Btn>)}</Row>
      <Note>New: quick notes fill the message box in one tap. Editable list in Settings.</Note>
    </Box>
  </Screen>;
}
