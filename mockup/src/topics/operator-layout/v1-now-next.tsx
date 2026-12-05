import { Box, Btn, Col, Row, Screen, Tag } from '../../kit';
import { ConfidencePreview, ItemSlides, LayerKeys, MessageBlock, ProjectionKeys, ProjectionPreview, ScheduleList, ServiceHeader, TimerBlock, ToolButtons, Transport } from '../../blocks';
import { useOperator } from '../../data/operator';

export const title = 'Now and next';
export const idea = 'The centre is one big Now / Next pair with huge Next and Back keys; only the current item’s slides are shown. Schedule is a narrow rail.';

export default function Variant() {
  const op = useOperator();
  return <Screen>
    <Row grow gap={0}>
      <Box basis={260} title={<ServiceHeader/>}>
        <Col grow scroll><ScheduleList op={op} keys={false}/></Col>
        <ToolButtons vertical/>
      </Box>
      <Col grow gap={0}>
        <Row gap={0}>
          <Box grow title={<span>Now <Tag>{op.onAirSlide?.code}</Tag> {op.onAirItem?.title}</span>} tally="air">
            <b style={{ fontSize: 22, whiteSpace: 'pre-line' }}>{op.onAirSlide?.text}</b>
          </Box>
          <Box grow title={<span>Next <Tag>{op.nextSlide?.code}</Tag> {op.nextItem?.title}</span>} tally="next">
            <span style={{ fontSize: 18, whiteSpace: 'pre-line' }}>{op.nextSlide?.text}</span>
          </Box>
        </Row>
        <Row gap={4} style={{ padding: 6 }}>
          <Btn big grow kbd="←" onClick={op.goPrev}>Back</Btn>
          <Btn big grow kbd="→ / Space" onClick={op.goNext}>Next</Btn>
          <Btn big kbd="PgDn" onClick={op.nextItemCue}>Next item</Btn>
        </Row>
        <Box grow scroll title={`${op.onAirItem?.title}, all slides`}>{op.onAirItem && <ItemSlides op={op} item={op.onAirItem} cols={3}/>}</Box>
        <Box><Transport op={op} compact/></Box>
      </Col>
      <Box basis={420} title="Outputs">
        <ProjectionPreview op={op}/>
        <ProjectionKeys op={op}/>
        <LayerKeys op={op}/>
        <ConfidencePreview op={op} w="60%"/>
        <TimerBlock op={op}/>
        <MessageBlock op={op}/>
      </Box>
    </Row>
  </Screen>;
}
