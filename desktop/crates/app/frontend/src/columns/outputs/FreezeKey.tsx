import { Icon } from '../../ui/Icons';
import { t } from '../../i18n';

type Props = { frozen: boolean; onFreeze: (frozen: boolean) => void };

export default function FreezeKey({ frozen, onFreeze }: Props) {
  return <button className="projection-key freeze-key" aria-pressed={frozen}
    title={frozen ? t("The outputs are frozen. Click to show what you have cued (F8).") : t("Hold the outputs still while you get the next thing ready (F8)")}
    onClick={() => onFreeze(!frozen)}>
    <Icon name="freeze"/><span>{frozen ? t("Unfreeze") : t("Freeze")}</span>
  </button>;
}
