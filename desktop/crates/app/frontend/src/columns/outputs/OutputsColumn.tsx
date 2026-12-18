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

type Props = {
  display: DisplayMode; cleared?: Cleared; frozen?: boolean; stage?: StageState; loading: Record<string, boolean>;
  items?: SessionItem[]; media: MediaFile[];
  onDisplay: (display: DisplayMode) => void; onLayer: (command: LayerCommand) => void; onOpenAudioSettings?: () => void; onError: (message: string) => void;
};

export default memo(function OutputsColumn({ display, cleared, frozen = false, stage, loading, items, media, onDisplay, onLayer, onOpenAudioSettings, onError }: Props) {
  const outputSizes = useOutputSizes(true);
  const screens = useScreens(onError);
  const split = useProjectionSplit(outputSizes.projection);
  useMotionKeys(onError);
  return <aside className="operator-controls" aria-label="Output controls and previews">
    <div ref={split.splitRef} className="output-split">
      <ProjectionPanel panelRef={split.panelRef} stageRef={split.stageRef} height={split.height} aspect={outputSizes.projection}
        display={display} cleared={cleared} frozen={frozen} loading={loading.projection} screens={screens}
        onDisplay={onDisplay} onLayer={onLayer}/>
      <SplitDivider split={split}/>
      <div className="output-lower">
        <ConfidencePanel aspect={outputSizes.confidence} loading={loading.confidence} screens={screens} stage={stage} onError={onError}/>
        <AudioPanel items={items} media={media} cleared={cleared} onLayer={onLayer} onOpenSettings={onOpenAudioSettings} onError={onError}/>
      </div>
    </div>
  </aside>;
});
