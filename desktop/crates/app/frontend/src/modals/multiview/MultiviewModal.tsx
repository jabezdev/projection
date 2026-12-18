import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';
import { outputKindLabel, type OutputDef, type OutputsConfig } from '../../output/outputs';
import type { Screens } from '../../columns/outputs/screens/useScreens';
import { ScreenSwitch } from '../../columns/outputs/screens/ScreenSwitch';
import PreviewFrame from '../../columns/outputs/PreviewFrame';
import { useOutputSizes } from '../../columns/outputs/useOutputSizes';

type Props = {
  outputs: OutputsConfig;
  screens: Screens;
  subStep: number;
  subSteps: number;
  onStepSubSlide: (delta: number) => void;
  onConfigure: () => void;
  onClose: () => void;
};

function outputSummary(def: OutputDef): string {
  const parts = [outputKindLabel(def.kind)];
  if (def.feed) parts.push(`No window, ${def.feed.width} x ${def.feed.height}`);
  if (def.look) parts.push(`Look: ${def.look}`);
  if (def.maxLines > 0) parts.push(`Max ${def.maxLines} lines`);
  if (def.mask.shape !== 'none') parts.push(`Mask: ${def.mask.shape}`);
  if (def.wall) parts.push(`Wall ${def.wall.columns}x${def.wall.rows} (${def.wall.column + 1},${def.wall.row + 1})`);
  if (def.mirror) parts.push('Mirrored');
  if (def.inset > 0) parts.push(`Inset ${def.inset}%`);
  return parts.join(', ');
}

export default function MultiviewModal({ outputs, screens, subStep, subSteps, onStepSubSlide, onConfigure, onClose }: Props) {
  const sizes = useOutputSizes(true);
  return <Modal onDismiss={onClose}>
    <section className="multiview-modal" role="dialog" aria-modal="true" aria-label="All outputs">
      <header className="surface-header">
        <div><h2>All outputs ({outputs.outputs.length})</h2></div>
        <div className="multiview-header-actions">
          {subSteps > 1 && <div className="output-substep" role="group" aria-label="Lower third sub-slide">
            <button type="button" aria-label="Previous sub-slide" disabled={subStep <= 0} onClick={() => onStepSubSlide(-1)}>&lsaquo;</button>
            <span>Sub-slide {Math.min(subStep + 1, subSteps)}/{subSteps}</span>
            <button type="button" aria-label="Next sub-slide" disabled={subStep + 1 >= subSteps} onClick={() => onStepSubSlide(1)}>&rsaquo;</button>
          </div>}
          <button type="button" className="multiview-btn" onClick={() => screens.identify()}>Identify screens</button>
          <button type="button" className="multiview-btn" onClick={onConfigure}><Icon name="settings"/><span>Configure outputs</span></button>
          <button autoFocus className="icon-button" aria-label="Close multiview" onClick={onClose}><Icon name="close"/></button>
        </div>
      </header>
      <div className="multiview-grid">
        {outputs.outputs.map(def => {
          const display = screens.state?.outputs[def.id];
          const aspect = sizes[def.id] ?? (def.kind === 'stage' ? 1.5 : 16 / 9);
          return <article key={def.id} className={`multiview-card${display?.shown ? ' is-live' : ''}`}>
            <header className="multiview-card-head">
              <h3>{def.name}</h3>
              <span className="multiview-role">{outputKindLabel(def.kind)}</span>
              {!def.feed && <ScreenSwitch output={def.id} name={def.name} screens={screens}/>}
            </header>
            <div className="multiview-card-preview">
              <PreviewFrame target={def.id} label={`${def.name} output`} aspect={aspect} live={false}/>
            </div>
            <footer className="multiview-card-foot">
              <span>{outputSummary(def)}</span>
              {display?.suspended && <span className="multiview-warn">Display disconnected</span>}
              {display?.singleMonitorFallback && display.shown && <span className="multiview-warn">Windowed on operator screen</span>}
            </footer>
          </article>;
        })}
      </div>
    </section>
  </Modal>;
}
