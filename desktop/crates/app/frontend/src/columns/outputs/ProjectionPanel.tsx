import type { CSSProperties, RefObject } from 'react';
import type { Cleared, DisplayMode, LayerCommand } from '../../api/useEngine';
import type { useScreens } from './screens/useScreens';
import { ScreenSwitch } from './screens/ScreenSwitch';
import LayerControls from './LayerControls';
import PreviewFrame from './PreviewFrame';
import ProjectionKeys from './ProjectionKeys';
import StatusChip from './StatusChip';
import DrawKey from './draw/DrawKey';
import type { Drawing } from './draw/drawing';

type Props = {
  panelRef: RefObject<HTMLElement | null>; stageRef: RefObject<HTMLDivElement | null>; height?: number;
  aspect: number; text: string; drawing?: Drawing; display: DisplayMode; cleared?: Cleared; frozen: boolean; loading?: boolean; screens: ReturnType<typeof useScreens>;
  onDisplay: (display: DisplayMode) => void; onLayer: (command: LayerCommand) => void;
};

export default function ProjectionPanel({ panelRef, stageRef, height, aspect, text, drawing, display, cleared, frozen, loading, screens, onDisplay, onLayer }: Props) {
  const style = height ? { height } as CSSProperties : undefined;
  return <section ref={panelRef} className={`output-panel projection-panel ${frozen ? 'is-frozen' : ''}`} style={style} aria-label="Projection">
    <header className="output-bar">
      <h2>Projection</h2>
      <StatusChip display={display} frozen={frozen} loading={loading}/>
      <span className="output-bar-fill"/>
      <DrawKey aspect={aspect} text={text} drawing={drawing}/>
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
