import { Icon } from '../../ui/Icons';
import type { Cleared, DisplayMode, Layer, LayerCommand } from '../../api/useEngine';
import { NOTHING_CLEARED, presets } from './presets';

const LAYERS: [Layer, string, string][] = [
  ['background', 'Background', 'F3'],
  ['slide', 'Text', 'F2'],
  ['graphics', 'Graphics', 'F6'],
  ['lower_third', 'Lower 3rd', 'F7'],
  ['overlays', 'Overlays', 'F9'],
];

type Props = { cleared?: Cleared; display: DisplayMode; onDisplay: (display: DisplayMode) => void; onCommand: (command: LayerCommand) => void };

export default function LayerControls({ cleared = NOTHING_CLEARED, display, onDisplay, onCommand }: Props) {
  const hiddenBy = (layer: Layer) => display === 'black' || ((layer === 'slide' || layer === 'lower_third') && display === 'clear');
  const isOn = (layer: Layer) => !(hiddenBy(layer) || cleared[layer]);
  const toggle = (layer: Layer) => {
    if (hiddenBy(layer)) onDisplay('live');
    if (!hiddenBy(layer) || cleared[layer]) onCommand({ type: 'clear_layer', payload: { layer } });
  };
  const { clear } = presets(cleared, display);
  return <div className="projection-keys is-layers" role="group" aria-label="Layers on the projection">
    {LAYERS.map(([layer, label, key]) => <button key={layer} className="layer-key" aria-pressed={isOn(layer)}
      title={isOn(layer) ? `${label} is showing. Click to take it off (${key}).` : `${label} is off. Click to bring it back (${key}).`}
      onClick={() => toggle(layer)}>{label}</button>)}
    <span className="projection-keys-gap" aria-hidden="true"/>
    <button className="projection-key is-clear" aria-pressed={clear} title={clear ? 'Text and graphics are cleared. Click to bring them back (F1).' : 'Clear the text and graphics; the background stays (F1)'}
      onClick={() => onCommand({ type: 'clear_all' })}>
      <Icon name="clear-all"/><span>Clear</span>
    </button>
  </div>;
}
