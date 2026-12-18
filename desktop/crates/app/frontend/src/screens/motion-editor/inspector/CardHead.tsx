import { Glyph } from '../glyphs';
import { t } from '../../../i18n';

type Props = { title: React.ReactNode; onUp?(): void; onDown?(): void; onRemove(): void };

export function CardHead({ title, onUp, onDown, onRemove }: Props) {
  return (
    <div className="insp-card-head">
      <span className="insp-card-title">{title}</span>
      {onUp && <button title={t("Move up")} onClick={onUp}><Glyph name="up" size={12}/></button>}
      {onDown && <button title={t("Move down")} onClick={onDown}><Glyph name="down" size={12}/></button>}
      <button title={t("Remove")} onClick={onRemove}><Glyph name="close" size={12}/></button>
    </div>
  );
}
