import { Icon } from '../../ui/Icons';
import type { Cleared, DisplayMode, Layer, LayerCommand } from '../../api/useEngine';

const LAYERS: [Layer, string, string][] = [
  ['slide', 'Words', 'F2'],
  ['background', 'Background', 'F3'],
  ['audio', 'Audio', 'F4'],
  ['messages', 'Messages', 'F5'],
  ['graphics', 'Graphics', 'F6'],
];

const NOTHING_CLEARED: Cleared = { background: false, slide: false, audio: false, messages: false, graphics: false };

type Props = { cleared?: Cleared; canRestore?: boolean; display: DisplayMode; onDisplay: (display: DisplayMode) => void; onCommand: (command: LayerCommand) => void };

export default function LayerControls({ cleared = NOTHING_CLEARED, canRestore, display, onDisplay, onCommand }: Props) {
  const isCleared = (layer: Layer) => cleared[layer] || (layer === 'slide' && display === 'clear');
  const toggle = (layer: Layer) => layer === 'slide' && display === 'clear' ? onDisplay('live') : onCommand({ type: 'clear_layer', payload: { layer } });
  return <div className="layer-strip" role="group" aria-label="Layers on the projection">
    {LAYERS.map(([layer, label, key]) => <button key={layer} className="layer-tile" aria-pressed={isCleared(layer)}
      title={isCleared(layer) ? `${label} is off. Click to bring it back (${key}).` : `Take the ${label.toLowerCase()} off (${key})`}
      onClick={() => toggle(layer)}>
      <span className="layer-tile-name">{label}</span>
      <span className="layer-tile-state">{isCleared(layer) ? 'Off' : 'On'}<kbd>{key}</kbd></span>
    </button>)}
    <button className="layer-tile is-action" title="Clear the words, background, audio and graphics; messages stay (F1)" onClick={() => onCommand({ type: 'clear_all' })}>
      <Icon name="clear-all"/><span className="layer-tile-name">Clear</span><kbd>F1</kbd>
    </button>
    <button className="layer-tile is-action" disabled={!canRestore} title={canRestore ? 'Bring back what the last clear took off (Shift+F1)' : 'Nothing to restore'} onClick={() => onCommand({ type: 'restore_clears' })}>
      <Icon name="restore"/><span className="layer-tile-name">Restore</span><kbd>⇧F1</kbd>
    </button>
  </div>;
}
