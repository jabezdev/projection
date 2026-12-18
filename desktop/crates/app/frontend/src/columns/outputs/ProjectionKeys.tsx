import { Icon } from '../../ui/Icons';
import type { Cleared, DisplayMode, LayerCommand } from '../../api/useEngine';
import FreezeKey from './FreezeKey';
import { NOTHING_CLEARED, presets } from './presets';
import { t } from '../../i18n';

type Props = { cleared?: Cleared; display: DisplayMode; frozen: boolean; onDisplay: (display: DisplayMode) => void; onCommand: (command: LayerCommand) => void };

export default function ProjectionKeys({ cleared = NOTHING_CLEARED, display, frozen, onDisplay, onCommand }: Props) {
  const logo = display === 'logo';
  const { black } = presets(cleared, display);
  return <div className="projection-keys is-three" role="group" aria-label={t("Projection overrides")}>
    <button className="projection-key is-logo" aria-pressed={logo} title={logo ? t("Logo is on. Click to go back to live (L).") : t("Show the logo instead of the cue (L)")}
      onClick={() => onDisplay(logo ? 'live' : 'logo')}>
      <Icon name="logo"/><span>{t("Logo")}</span>
    </button>
    <button className="projection-key is-black" aria-pressed={black} title={black ? t("The projection is black. Click to bring back what was showing (B).") : t("Hide the background, text and graphics (B)")}
      onClick={() => onCommand({ type: 'toggle_black' })}>
      <Icon name="black"/><span>{t("Black")}</span>
    </button>
    <FreezeKey frozen={frozen} onFreeze={value => onCommand({ type: 'set_frozen', payload: { frozen: value } })}/>
  </div>;
}
