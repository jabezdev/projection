import { SlidePreview } from '../../song/SlidePreview';
import { withSongLook } from '../../output/looks';
import type { Look, OutputConfig } from '../../output/outputState';
import { Icon } from '../../ui/Icons';
import { t } from '../../i18n';

type Props = { look: Look; config: OutputConfig; text: string; background?: string; selected: boolean; isDefault: boolean; onPick: () => void; onEdit: () => void };

export default function LookCard({ look, config, text, background = '', selected, isDefault, onPick, onEdit }: Props) {
  return <div className="look-card" aria-selected={selected}>
    <button className="look-card-pick" aria-pressed={selected} onClick={onPick}>
      <SlidePreview text={text} background={background} config={withSongLook(config, { id: look.id })}/>
      <span>{look.name}</span>
    </button>
    {isDefault && <span className="look-card-tag">{t("Default")}</span>}
    <button className="look-card-edit" aria-label={t("Edit {name}", { name: look.name })} onClick={onEdit}><Icon name="edit"/>{t("Edit")}</button>
  </div>;
}
