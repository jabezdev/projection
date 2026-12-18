import { Icon } from '../../ui/Icons';
import { t } from '../../i18n';

type Props = { label: string; itemOnly: boolean; disabled: boolean; dragging: boolean; onInsert: (anchor: HTMLElement) => void; onSection: () => void };

export default function InsertGap({ label, itemOnly, disabled, dragging, onInsert, onSection }: Props) {
  return <div className={`schedule-gap${dragging ? ' is-dragging' : ''}`}>
    <div className="schedule-gap-zone">
      <span className="schedule-gap-line" aria-hidden="true"/>
      <span className="schedule-gap-actions">
        <button data-rundown-insert="" disabled={disabled} aria-label={label} title={label} onClick={event => onInsert(event.currentTarget)}><Icon name="plus"/><span>{t("Insert item")}</span></button>
        {!itemOnly && <button disabled={disabled} title={t("Start a new section here")} onClick={onSection}><Icon name="plus"/><span>{t("Insert section")}</span></button>}
      </span>
    </div>
  </div>;
}
