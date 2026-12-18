import { memo } from 'react';
import type { Cleared, DisplayMode, LayerCommand, StageState } from '../../api/useEngine';
import type { MediaFile, SessionItem } from '../../api/models';
import { useScreens } from './screens/useScreens';
import { useMotionKeys } from './useMotionKeys';
import { useOutputSizes } from './useOutputSizes';
import { useProjectionSplit } from './useProjectionSplit';
import AudioPanel from './audio/AudioPanel';
import ConfidencePanel from './ConfidencePanel';
import ProjectionPanel from './ProjectionPanel';
import SplitDivider from './SplitDivider';
import type { Drawing } from './draw/drawing';

type Props = {
  display: DisplayMode; text?: string; drawing?: Drawing; cleared?: Cleared; frozen?: boolean; stage?: StageState; loading: Record<string, boolean>;
  items?: SessionItem[]; media: MediaFile[];
  onDisplay: (display: DisplayMode) => void; onLayer: (command: LayerCommand) => void; onError: (message: string) => void;
};

export default memo(function OutputsColumn({ display, text = '', drawing, cleared, frozen = false, stage, loading, items, media, onDisplay, onLayer, onError }: Props) {
  const outputSizes = useOutputSizes(true);
  const screens = useScreens(onError);
  const split = useProjectionSplit(outputSizes.projection);
  useMotionKeys(onError);
  return <aside className="operator-controls" aria-label="Output controls and previews">
    <div ref={split.splitRef} className="output-split">
      <ProjectionPanel panelRef={split.panelRef} stageRef={split.stageRef} height={split.height} aspect={outputSizes.projection} text={text} drawing={drawing}
        display={display} cleared={cleared} frozen={frozen} loading={loading.projection} screens={screens}
        onDisplay={onDisplay} onLayer={onLayer}/>
      <SplitDivider split={split}/>
      <div className="output-lower">
        <ConfidencePanel aspect={outputSizes.confidence} loading={loading.confidence} screens={screens} stage={stage} onError={onError}/>
        <AudioPanel items={items} media={media} cleared={cleared} onLayer={onLayer} onError={onError}/>
      </div>
    </div>
  </aside>;
});
