import { useState, type ReactNode } from 'react';
import { Box, Btn, Col, Grid, Row, Screen, Spacer } from '../../kit';
import { ConfidencePreview, LayerKeys, MessageBlock, ProjectionPreview, ScreenSwitch, TimerControls, TimerPresets, TimerReadout } from '../../blocks';
import { useOperator } from '../../data/operator';

export const title = 'Accordion, keys pinned';
export const idea = 'Each part folds to a one-line summary that still shows its state (timer, note, screen on/off). The five big emergency keys are pinned to the bottom of the column so they never move.';

function Fold({ name, open, onToggle, summary, children }: { name: string; open: boolean; onToggle: () => void; summary: ReactNode; children: ReactNode }) {
  return <Col gap={4} style={{ borderBottom: '1.5px solid #111', padding: '6px 8px' }}>
    <Row center gap={6}><b style={{ cursor: 'pointer', width: 120 }} onClick={onToggle}>{open ? '▾' : '▸'} {name}</b><Row grow center gap={4} end>{summary}</Row></Row>
    {open && children}
  </Col>;
}

export default function Variant() {
  const op = useOperator();
  const [open, setOpen] = useState<Record<string, boolean>>({ Projection: true, Confidence: false, Timer: true, Note: false });
  const fold = (name: string) => ({ name, open: open[name], onToggle: () => setOpen(o => ({ ...o, [name]: !o[name] })) });
  return <Screen>
    <Col grow gap={0} scroll>
      <Fold {...fold('Projection')} summary={<ScreenSwitch op={op} name="projection"/>}><ProjectionPreview op={op}/><LayerKeys op={op}/></Fold>
      <Fold {...fold('Confidence')} summary={<ScreenSwitch op={op} name="confidence"/>}><ConfidencePreview op={op}/></Fold>
      <Fold {...fold('Timer')} summary={<><TimerReadout op={op} size={16}/><TimerControls op={op}/></>}><TimerPresets op={op}/></Fold>
      <Fold {...fold('Note')} summary={<><span className="wf-muted">{op.message.text.slice(0, 18)}…</span><Btn small on={op.message.shown} onClick={op.toggleMessage}>{op.message.shown ? 'Hide' : 'Show'}</Btn></>}><MessageBlock op={op}/></Fold>
      <Spacer/>
    </Col>
    <Box>
      <Grid cols={3} gap={4}>
        <Btn big on={op.display === 'logo'} kbd="L" onClick={() => op.setDisplay('logo')}>Logo</Btn>
        <Btn big on={op.display === 'black'} kbd="B" onClick={() => op.setDisplay('black')}>Black</Btn>
        <Btn big on={op.frozen} kbd="F8" onClick={op.toggleFreeze}>{op.frozen ? 'Unfreeze' : 'Freeze'}</Btn>
      </Grid>
      <Grid cols={2} gap={4}>
        <Btn big kbd="F1" onClick={op.clearAll}>Clear all</Btn>
        <Btn big kbd="⇧F1" disabled={!op.canRestore} onClick={op.restore}>Restore</Btn>
      </Grid>
    </Box>
  </Screen>;
}
