import { useState } from 'react';
import { Box, Btn, Col, Field, Img, Row, Screen, Segmented, Spacer, Tag } from '../../kit';
import { AddItemMenu, ConfidencePreview, LayerKeys, MessageBlock, ProjectionKeys, ProjectionPreview, ScheduleList, ServiceHeader, SlideStream, TimerBlock, ToolButtons, Transport } from '../../blocks';
import { useOperator, type Operator } from '../../data/operator';

export const title = 'Prep and Live modes';
export const idea = 'A top switch between Prep (build and edit the service, roomy editor) and Live (no editing at all, slides plus outputs only). Removes clutter during the service.';

function Live({ op }: { op: Operator }) {
  return <Row grow gap={0}>
    <Box grow title="Slides"><Col grow scroll><SlideStream op={op}/></Col><Transport op={op} compact/></Box>
    <Box basis={520} title="Outputs">
      <ProjectionPreview op={op}/>
      <ProjectionKeys op={op} big/>
      <LayerKeys op={op}/>
      <Row gap={6}><ConfidencePreview op={op} w="50%"/><Col grow><TimerBlock op={op}/></Col></Row>
      <MessageBlock op={op}/>
    </Box>
  </Row>;
}

function Prep({ op }: { op: Operator }) {
  return <Row grow gap={0}>
    <Box basis={420} title="Schedule" actions={<AddItemMenu/>}><Col grow scroll><ScheduleList op={op} gaps/></Col></Box>
    <Box grow title={<span>Editing: Morning Light <Tag>for this service</Tag></span>}>
      <Row gap={6}><Field label="Title" value="Morning Light" grow/><Field label="Key" value="G"/></Row>
      <b>Arrangement</b>
      <Row gap={2} wrap>{['V1', 'C', 'V2', 'C', 'B', 'C', '+'].map((c, i) => <Btn key={i} small>{c}</Btn>)}</Row>
      <Field area={12} value={'[Verse 1]\nMorning light is breaking through\nEvery shadow made new\n\n[Chorus]\nRise, rise, the dawn has come'}/>
      <b>Graphics under lines</b>
      <Row gap={4}><Btn small>✦ RISE, under C</Btn><Btn small>✦ FAITHFUL, under B</Btn><Btn small>+ Graphic</Btn></Row>
    </Box>
    <Box basis={300} title="Preview"><Img label="slide preview"/><Img label="background"/><Spacer/><Btn wide>Save</Btn></Box>
  </Row>;
}

export default function Variant() {
  const op = useOperator();
  const [mode, setMode] = useState('Live');
  return <Screen>
    <Box>
      <Row center gap={8}>
        <ServiceHeader/>
        <Segmented options={['Prep', 'Live']} value={mode} onChange={setMode}/>
        <Spacer/>
        <ToolButtons/>
      </Row>
    </Box>
    {mode === 'Live' ? <Live op={op}/> : <Prep op={op}/>}
  </Screen>;
}
