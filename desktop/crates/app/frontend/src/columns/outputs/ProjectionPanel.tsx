import type { CSSProperties, RefObject } from 'react';
import type { Cleared, DisplayMode, LayerCommand } from '../../api/useEngine';
import { Icon } from '../../ui/Icons';
import type { useScreens } from './screens/useScreens';
import { ScreenSwitch } from './screens/ScreenSwitch';
import LayerControls from './LayerControls';
import PreviewFrame from './PreviewFrame';
import ProjectionKeys from './ProjectionKeys';
import StatusChip from './StatusChip';

type Props = {
  panelRef: RefObject<HTMLElement | null>; stageRef: RefObject<HTMLDivElement | null>; height?: number;
  aspect: number; display: DisplayMode; cleared?: Cleared; frozen: boolean; loading?: boolean; screens: ReturnType<typeof useScreens>;
  outputCount: number; overlayCount: number; subStep: number; subSteps: number;
  onDisplay: (display: DisplayMode) => void; onLayer: (command: LayerCommand) => void;
  onOpenMultiview: () => void; onOpenOverlays: () => void; onStepSubSlide: (delta: number) => void;
};

export default function ProjectionPanel({
  panelRef, stageRef, height, aspect, display, cleared, frozen, loading, screens,
  outputCount, overlayCount, subStep, subSteps, onDisplay, onLayer, onOpenMultiview, onOpenOverlays, onStepSubSlide,
}: Props) {
  const style = height ? { height } as CSSProperties : undefined;
  return <section ref={panelRef} className={`output-panel projection-panel ${frozen ? 'is-frozen' : ''}`} style={style} aria-label="Projection">
    <header className="output-bar">
      <h2>Projection</h2>
      <StatusChip display={display} frozen={frozen} loading={loading}/>
      {subSteps > 1 && <div className="output-substep" role="group" aria-label="Lower third sub-slide">
        <button type="button" aria-label="Previous sub-slide" disabled={subStep <= 0} onClick={() => onStepSubSlide(-1)}>&lsaquo;</button>
        <span>{Math.min(subStep + 1, subSteps)}/{subSteps}</span>
        <button type="button" aria-label="Next sub-slide" disabled={subStep + 1 >= subSteps} onClick={() => onStepSubSlide(1)}>&rsaquo;</button>
      </div>}
      <span className="output-bar-fill"/>
      <button type="button" className={`output-bar-action${overlayCount > 0 ? ' is-active' : ''}`} title="Audience messages, props, announcements and signage (Ctrl+M)" onClick={onOpenOverlays}>
        <Icon name="message"/><span>{overlayCount > 0 ? `Overlays (${overlayCount})` : 'Overlays'}</span>
      </button>
      <button type="button" className="output-bar-action" title="Open multiview for all outputs" onClick={onOpenMultiview}>
        <Icon name="grid"/><span>{outputCount > 2 ? `All (${outputCount})` : 'All'}</span>
      </button>
      <ScreenSwitch output="projection" name="Projection" screens={screens}/>
    </header>
    <div className="projection-deck">
      <div ref={stageRef} className="projection-stage">
        <PreviewFrame target="projection" label="Projection output" aspect={aspect}/>
        {frozen && <div className="frozen-banner" role="status"><strong>Frozen</strong><span>The audience still sees this</span></div>}
      </div>
      <ProjectionKeys cleared={cleared} display={display} frozen={frozen} onDisplay={onDisplay} onCommand={onLayer}/>
      <LayerControls cleared={cleared} display={display} onDisplay={onDisplay} onCommand={onLayer}/>
    </div>
  </section>;
}
