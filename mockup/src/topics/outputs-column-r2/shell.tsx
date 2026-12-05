import type { ReactNode } from 'react';
import { Box, Btn, Grid, Row, Screen, Tag } from '../../kit';
import { ConfidencePreview, MessageBlock, ProjectionPreview, ScreenSwitch, TimerControls, TimerPresets, TimerReadout } from '../../blocks';
import { layers, type Operator } from '../../data/operator';

export default function Shell({ op, audio }: { op: Operator; audio: ReactNode }) {
  return <Screen>
    <Box>
      <Row center gap={6}><b className="wf-grow">PROJECTION {op.frozen && <Tag>Frozen</Tag>}</b><ScreenSwitch op={op} name="projection"/></Row>
      <ProjectionPreview op={op}/>
    </Box>
    <Box>
      <Grid cols={5} gap={4}>
        <Btn big on={op.display === 'logo'} kbd="L" onClick={() => op.setDisplay('logo')}>Logo</Btn>
        <Btn big on={op.display === 'black'} kbd="B" onClick={() => op.setDisplay('black')}>Black</Btn>
        <Btn big kbd="F1" onClick={op.clearAll}>Clear</Btn>
        <Btn big kbd="⇧F1" disabled={!op.canRestore} onClick={op.restore}>Restore</Btn>
        <Btn big on={op.frozen} kbd="F8" onClick={op.toggleFreeze}>Freeze</Btn>
        {layers.map(([layer, label, key]) => <Btn key={layer} big tally={op.cleared[layer] && 'off'} kbd={key} onClick={() => op.toggleLayer(layer)}>{label}</Btn>)}
      </Grid>
    </Box>
    <Row gap={0}>
      <Box grow title="Confidence" actions={<ScreenSwitch op={op} name="confidence"/>}><ConfidencePreview op={op}/></Box>
      <Box basis={200} title="Audio">{audio}</Box>
    </Row>
    <Box grow title="Timer and notes" actions={<><TimerControls op={op}/><TimerReadout op={op}/></>}>
      <TimerPresets op={op}/>
      <MessageBlock op={op}/>
    </Box>
  </Screen>;
}
