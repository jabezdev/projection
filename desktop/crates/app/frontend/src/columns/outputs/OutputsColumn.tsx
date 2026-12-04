import { memo } from 'react';
import type { Cleared, DisplayMode, LayerCommand, StageState } from '../../api/useEngine';
import { ScreenSwitch } from './screens/ScreenSwitch';
import { useScreens } from './screens/useScreens';
import { useOutputSizes } from './useOutputSizes';
import ConfidencePanel from './ConfidencePanel';
import DisplayOverrides from './DisplayOverrides';
import FreezeKey from './FreezeKey';
import LayerControls from './LayerControls';
import MotionControl from './MotionControl';
import './motion.css';
import PreviewFrame from './PreviewFrame';
import StatusChip from './StatusChip';
import StagePanel from './stage/StagePanel';

type Props = {
  display: DisplayMode; cleared?: Cleared; frozen?: boolean; canRestore?: boolean; stage?: StageState; loading: Record<string, boolean>;
  activeItemId?: string | null; activeThemeId?: string | null; onPickTheme?: (itemId: string) => void;
  onDisplay: (display: DisplayMode) => void; onLayer: (command: LayerCommand) => void; onError: (message: string) => void;
};

export default memo(function OutputsColumn({ display, cleared, frozen = false, canRestore, stage, loading, activeItemId, activeThemeId, onPickTheme, onDisplay, onLayer, onError }: Props) {
  const outputSizes = useOutputSizes(true);
  const screens = useScreens(onError);
  return <aside className="operator-controls" aria-label="Output controls and previews">
    <section className={`output-panel projection-panel ${frozen ? 'is-frozen' : ''}`} aria-label="Projection">
      <header className="output-bar">
        <h2>Projection</h2>
        <StatusChip display={display} frozen={frozen} loading={loading.projection}/>
        <span className="output-bar-fill"/>
        <DisplayOverrides display={display} onDisplay={onDisplay}/>
        <ScreenSwitch output="projection" name="Projection" screens={screens}/>
      </header>
      <div className="projection-stage">
        <PreviewFrame target="projection" label="Projection output" aspect={outputSizes.projection}/>
        {frozen && <div className="frozen-banner" role="status"><strong>Frozen</strong><span>The audience still sees this</span></div>}
      </div>
      <div className="projection-keys">
        <LayerControls cleared={cleared} canRestore={canRestore} display={display} onDisplay={onDisplay} onCommand={onLayer}/>
        <FreezeKey frozen={frozen} onFreeze={value => onLayer({ type: 'set_frozen', payload: { frozen: value } })}/>
      </div>
      <MotionControl itemId={activeItemId} itemThemeId={activeThemeId} onPickTheme={onPickTheme} onError={onError}/>
    </section>
    <ConfidencePanel aspect={outputSizes.confidence} loading={loading.confidence} screens={screens}/>
    <StagePanel stage={stage} onError={onError}/>
  </aside>;
});
