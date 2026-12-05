import { Box, Btn, Grid, Row, Screen, Tag } from '../../kit';
import { ConfidencePreview, MessageBlock, ProjectionPreview, ScreenSwitch, TimerControls, TimerPresets, TimerReadout } from '../../blocks';
import { layers, useOperator } from '../../data/operator';

export const title = 'Picked in round 1';
export const idea = 'All ten projection keys as one 5×2 pad of equal big buttons, like a Stream Deck: top row the overrides, bottom row the layers. Confidence and timer sit side by side below.';

export default function Variant() {
  const op = useOperator();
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
      <Box basis={200} title="Timer">
        <TimerReadout op={op} size={32}/>
        <TimerControls op={op}/>
      </Box>
    </Row>
    <Box grow title="Presets and note">
      <TimerPresets op={op}/>
      <MessageBlock op={op}/>
    </Box>
  </Screen>;
}
