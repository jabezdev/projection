import type { ReactNode } from 'react';
import { t } from '../../../i18n';

type Props = { title?: string; notes: ReactNode; onTitle: (title: string) => void };

export default function SectionItemEditor({ title, notes, onTitle }: Props) {
  return <div className="item-layout section-editor">
    <label className="item-field item-title">{t("Section name")}<input aria-label={t("Section name")} value={title || ''} placeholder={t("Praise & Worship")} onChange={e => onTitle(e.target.value)}/></label>
    <p className="field-hint">{t("Groups the items below it, up to the next section. In the left column the section collapses as one, and cueing passes over its name.")}</p>
    {notes}
  </div>;
}
