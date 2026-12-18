import { Icon } from '../../ui/Icons';
import type { Cleared, DisplayMode, Layer, LayerCommand } from '../../api/useEngine';
import { NOTHING_CLEARED, presets } from './presets';
import { t } from '../../i18n';

const LAYERS: [Layer, string, string][] = [
  ['background', t("Background"), t("F3")],
  ['slide', t("Text"), t("F2")],
  ['graphics', t("Graphics"), t("F6")],
];

type Props = { cleared?: Cleared; display: DisplayMode; onDisplay: (display: DisplayMode) => void; onCommand: (command: LayerCommand) => void };

export default function LayerControls({ cleared = NOTHING_CLEARED, display, onDisplay, onCommand }: Props) {
  const hiddenBy = (layer: Layer) => display === 'black' || (layer === 'slide' && display === 'clear');
  const isOn = (layer: Layer) => !(hiddenBy(layer) || cleared[layer]);
  const toggle = (layer: Layer) => {
    if (hiddenBy(layer)) onDisplay('live');
    if (!hiddenBy(layer) || cleared[layer]) onCommand({ type: 'clear_layer', payload: { layer } });
  };
  const { clear } = presets(cleared, display);
  return <div className="projection-keys is-layers" role="group" aria-label={t("Layers on the projection")}>
    {LAYERS.map(([layer, label, key]) => <button key={layer} className="layer-key" aria-pressed={isOn(layer)}
      title={isOn(layer) ? t("{label} is showing. Click to take it off ({key}).", { label, key }) : t("{label} is off. Click to bring it back ({key}).", { label, key })}
      onClick={() => toggle(layer)}>{label}</button>)}
    <span className="projection-keys-gap" aria-hidden="true"/>
    <button className="projection-key is-clear" aria-pressed={clear} title={clear ? t("Text and graphics are cleared. Click to bring them back (F1).") : t("Clear the text and graphics; the background stays (F1)")}
      onClick={() => onCommand({ type: 'clear_all' })}>
      <Icon name="clear-all"/><span>{t("Clear")}</span>
    </button>
  </div>;
}
