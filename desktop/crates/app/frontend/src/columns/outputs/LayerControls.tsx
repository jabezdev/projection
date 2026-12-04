import { Icon, type IconName } from '../../ui/Icons';
import type { Cleared, DisplayMode, Layer, LayerCommand } from '../../api/useEngine';

const LAYERS: [Layer, string, string][] = [
  ['slide', 'Words', 'F2'],
  ['background', 'Background', 'F3'],
  ['audio', 'Audio', 'F4'],
  ['messages', 'Messages', 'F5'],
];

const NOTHING_CLEARED: Cleared = { background: false, slide: false, audio: false, messages: false };

type Props = { cleared?: Cleared; canRestore?: boolean; display: DisplayMode; onDisplay: (display: DisplayMode) => void; onCommand: (command: LayerCommand) => void };

export default function LayerControls({ cleared = NOTHING_CLEARED, canRestore, display, onDisplay, onCommand }: Props) {
  const isCleared = (layer: Layer) => cleared[layer] || (layer === 'slide' && display === 'clear');
  const toggle = (layer: Layer) => layer === 'slide' && display === 'clear' ? onDisplay('live') : onCommand({ type: 'clear_layer', payload: { layer } });
  return <div className="layer-controls" role="group" aria-label="Clear layers">
    <div className="layer-keys">
      {LAYERS.map(([layer, label, key]) => <button key={layer} className="layer-key" aria-pressed={isCleared(layer)}
        title={isCleared(layer) ? `${label} cleared. Click to bring it back (${key}).` : `Clear the ${label.toLowerCase()} (${key})`}
        onClick={() => toggle(layer)}>
        <Icon name={`clear-${layer}` as IconName}/><span>{label}</span><kbd>{key}</kbd>
      </button>)}
    </div>
    <div className="layer-keys is-wide">
      <button className="layer-key is-clear-all" title="Clear the words, background and audio; messages stay (F1)" onClick={() => onCommand({ type: 'clear_all' })}>
        <Icon name="clear-all"/><span>Clear all</span><kbd>F1</kbd>
      </button>
      <button className="layer-key" disabled={!canRestore} title="Bring back what the last clear took off (Shift+F1)" onClick={() => onCommand({ type: 'restore_clears' })}>
        <Icon name="restore"/><span>Restore</span><kbd>⇧F1</kbd>
      </button>
    </div>
  </div>;
}
