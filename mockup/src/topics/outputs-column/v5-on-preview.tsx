import type { ReactNode } from 'react';
import { Box, Btn, Col, Pop, Row, Screen } from '../../kit';
import { ConfidencePreview, MessageBlock, ProjectionPreview, ScreenSwitch, TimerControls, TimerPresets, TimerReadout } from '../../blocks';
import { layers, useOperator } from '../../data/operator';

export const title = 'Controls on the previews';
export const idea = 'Previews as big as the column allows. Layer toggles sit along the projection’s bottom edge, overrides in a slim rail beside it; the timer and note float on the confidence preview and open small popovers.';

const Over = ({ at, children }: { at: React.CSSProperties; children: ReactNode }) => <div style={{ position: 'absolute', zIndex: 2, ...at }}>{children}</div>;

export default function Variant() {
  const op = useOperator();
  return <Screen>
    <Box grow>
      <Row center gap={6}><b className="wf-grow">PROJECTION</b><ScreenSwitch op={op} name="projection"/></Row>
      <Row gap={4}>
        <Col gap={4} basis={64}>
          <Btn small on={op.display === 'logo'} onClick={() => op.setDisplay('logo')}>Logo</Btn>
          <Btn small on={op.display === 'black'} onClick={() => op.setDisplay('black')}>Black</Btn>
          <Btn small onClick={op.clearAll}>Clear</Btn>
          <Btn small disabled={!op.canRestore} onClick={op.restore}>Restore</Btn>
          <Btn small on={op.frozen} onClick={op.toggleFreeze}>Freeze</Btn>
        </Col>
        <div style={{ position: 'relative', flex: 1 }}>
          <ProjectionPreview op={op}/>
          <Over at={{ left: 4, right: 4, bottom: 4 }}><Row gap={2}>{layers.map(([layer, label]) => <Btn key={layer} small grow tally={op.cleared[layer] && 'off'} onClick={() => op.toggleLayer(layer)}>{label}</Btn>)}</Row></Over>
        </div>
      </Row>
      <Row center gap={6}><b className="wf-grow">CONFIDENCE</b><ScreenSwitch op={op} name="confidence"/></Row>
      <div style={{ position: 'relative' }}>
        <ConfidencePreview op={op}/>
        <Over at={{ top: 22, right: 4 }}><Pop label={<TimerReadout op={op} size={16}/>} right><TimerControls op={op}/><TimerPresets op={op}/></Pop></Over>
        <Over at={{ left: 4, bottom: 18 }}><Pop label={op.message.shown ? '✉ Note on' : '✉ Note'}><MessageBlock op={op}/></Pop></Over>
      </div>
    </Box>
  </Screen>;
}
