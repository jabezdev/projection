import type { Editor } from './useEditor';
import { t } from '../../i18n';

export default function PreviewText({ ed }: { ed: Editor }) {
  const fields = ed.template.fields ?? [];
  if (!fields.length) return null;
  return (
    <div className="me-sample">
      <span className="me-sample-title">{t("Preview text")}</span>
      {fields.map(f => (
        <label key={f.key} className="me-sample-field">
          {fields.length > 1 && <span>{f.label}</span>}
          <input value={ed.fields[f.key] ?? ''} placeholder={f.label} aria-label={t("Preview {label}", { label: f.label })} onChange={e => ed.setFields({ ...ed.fields, [f.key]: e.target.value })}/>
        </label>
      ))}
    </div>
  );
}
