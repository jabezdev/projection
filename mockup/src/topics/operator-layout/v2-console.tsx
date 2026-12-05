import { Box, Btn, Col, Row, Screen, Spacer } from '../../kit';
import { ConfidencePreview, LayerKeys, MessageBlock, ProjectionPreview, ScheduleList, ServiceHeader, SlideStream, TimerBlock, ToolButtons, Transport } from '../../blocks';
import { useOperator } from '../../data/operator';

export const title = 'Switcher console';
export const idea = 'Like a video switcher: outputs across the top, slides in the middle, and a fixed hardware-style key bar along the bottom that never moves.';

export default function Variant() {
  const op = useOperator();
  return <Screen>
    <Row gap={0}>
      <Box grow title="Projection"><ProjectionPreview op={op}/></Box>
      <Box basis={300} title="Confidence"><ConfidencePreview op={op}/></Box>
      <Box basis={360} title="Stage"><TimerBlock op={op}/><MessageBlock op={op}/></Box>
      <Box basis={340} title="Media"><Transport op={op}/></Box>
    </Row>
    <Row grow gap={0}>
      <Box basis={320} title={<ServiceHeader/>}><Col grow scroll><ScheduleList op={op}/></Col></Box>
      <Box grow title="Slides"><Col grow scroll><SlideStream op={op} cols={5}/></Col></Box>
    </Row>
    <Box>
      <Row center gap={6}>
        <Btn big kbd="←" onClick={op.goPrev}>Back</Btn>
        <Btn big kbd="→" onClick={op.goNext}>Next</Btn>
        <span className="wf-muted">|</span>
        <Btn big on={op.display === 'logo'} kbd="L" onClick={() => op.setDisplay('logo')}>Logo</Btn>
        <Btn big on={op.display === 'black'} kbd="B" onClick={() => op.setDisplay('black')}>Black</Btn>
        <Btn big kbd="F1" onClick={op.clearAll}>Clear all</Btn>
        <Btn big disabled={!op.canRestore} kbd="⇧F1" onClick={op.restore}>Restore</Btn>
        <Btn big on={op.frozen} kbd="F8" onClick={op.toggleFreeze}>Freeze</Btn>
        <span className="wf-muted">|</span>
        <LayerKeys op={op}/>
        <Spacer/>
        <ToolButtons/>
      </Row>
    </Box>
  </Screen>;
}
