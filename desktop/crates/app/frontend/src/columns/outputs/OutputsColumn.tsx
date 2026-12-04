import { memo } from 'react';
import type { Cleared, DisplayMode, LayerCommand, StageState } from '../../api/useEngine';
import { ScreenSwitch } from './screens/ScreenSwitch';
import { useScreens } from './screens/useScreens';
import { useOutputSizes } from './useOutputSizes';
import DisplayOverrides from './DisplayOverrides';
import LayerControls from './LayerControls';
import MotionControl from './MotionControl';
import './motion.css';
import PreviewFrame from './PreviewFrame';
import StagePanel from './stage/StagePanel';

type Props = {
  display: DisplayMode; cleared?: Cleared; frozen?: boolean; canRestore?: boolean; stage?: StageState; loading: Record<string, boolean>;
  onDisplay: (display: DisplayMode) => void; onLayer: (command: LayerCommand) => void; onError: (message: string) => void;
};

export default memo(function OutputsColumn({ display, cleared, frozen, canRestore, stage, loading, onDisplay, onLayer, onError }: Props) {
  const outputSizes = useOutputSizes(true);
  const screens = useScreens(onError);
  return <aside className="operator-controls" aria-label="Output controls and previews">
    <section className={`output-panel ${frozen ? 'is-frozen' : ''}`} aria-label="Projection">
      <header className="output-bar">
        <h2>Projection</h2>
        {frozen ? <span className="on-air-pending is-frozen" role="status">Frozen: your changes are hidden</span>
          : loading.projection && <span className="on-air-pending" role="status">Loading… previous picture still on air</span>}
        <ScreenSwitch output="projection" name="Projection" screens={screens}/>
      </header>
      <DisplayOverrides display={display} frozen={frozen} onDisplay={onDisplay} onFreeze={value => onLayer({ type: 'set_frozen', payload: { frozen: value } })}/>
      <LayerControls cleared={cleared} canRestore={canRestore} display={display} onDisplay={onDisplay} onCommand={onLayer}/>
      <MotionControl onError={onError}/>
      <PreviewFrame target="projection" label="Projection output" aspect={outputSizes.projection}/>
    </section>
    <section className="output-panel" aria-label="Confidence">
      <header className="output-bar">
        <h2>Confidence</h2>
        {loading.confidence && <span className="on-air-pending" role="status">Loading…</span>}
        <ScreenSwitch output="confidence" name="Confidence" screens={screens}/>
      </header>
      <PreviewFrame target="confidence" label="Confidence output" aspect={outputSizes.confidence} className="confidence-preview-surface"/>
    </section>
    <StagePanel stage={stage} onError={onError}/>
  </aside>;
});
