import { memo } from 'react';
import type { Cleared, DisplayMode, LayerCommand, StageState } from '../../api/useEngine';
import type { MediaFile, SessionItem } from '../../api/models';
import type { Screens } from './screens/useScreens';
import { useMotionKeys } from './useMotionKeys';
import { useOutputSizes } from './useOutputSizes';
import { useProjectionSplit } from './useProjectionSplit';
import AudioPanel from './audio/AudioPanel';
import ConfidencePanel from './ConfidencePanel';
import ProjectionPanel from './ProjectionPanel';
import SplitDivider from './SplitDivider';

type Props = {
  display: DisplayMode; cleared?: Cleared; frozen?: boolean; stage?: StageState; loading: Record<string, boolean>;
  items?: SessionItem[]; media: MediaFile[]; screens: Screens; outputCount: number; overlayCount: number; subStep: number; subSteps: number;
  onDisplay: (display: DisplayMode) => void; onLayer: (command: LayerCommand) => void;
  onOpenMultiview: () => void; onOpenOverlays: () => void; onStepSubSlide: (delta: number) => void; onError: (message: string) => void;
};

export default memo(function OutputsColumn({
  display, cleared, frozen = false, stage, loading, items, media, screens, outputCount, overlayCount, subStep, subSteps,
  onDisplay, onLayer, onOpenMultiview, onOpenOverlays, onStepSubSlide, onError,
}: Props) {
  const outputSizes = useOutputSizes(true);
  const split = useProjectionSplit(outputSizes.projection ?? 16 / 9);
  useMotionKeys(onError);
  return <aside className="operator-controls" aria-label="Output controls and previews">
    <div ref={split.splitRef} className="output-split">
      <ProjectionPanel panelRef={split.panelRef} stageRef={split.stageRef} height={split.height} aspect={outputSizes.projection ?? 16 / 9}
        display={display} cleared={cleared} frozen={frozen} loading={loading.projection} screens={screens}
        outputCount={outputCount} overlayCount={overlayCount} subStep={subStep} subSteps={subSteps}
        onDisplay={onDisplay} onLayer={onLayer} onOpenMultiview={onOpenMultiview} onOpenOverlays={onOpenOverlays} onStepSubSlide={onStepSubSlide}/>
      <SplitDivider split={split}/>
      <div className="output-lower">
        <ConfidencePanel aspect={outputSizes.confidence ?? 1.5} loading={loading.confidence} screens={screens} stage={stage} onError={onError}/>
        <AudioPanel items={items} media={media} cleared={cleared} onLayer={onLayer} onError={onError}/>
      </div>
    </div>
  </aside>;
});
