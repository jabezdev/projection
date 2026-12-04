import type { Editor } from './useEditor';

export default function PreviewText({ ed }: { ed: Editor }) {
  const fields = ed.template.fields ?? [];
  if (!fields.length) return null;
  return (
    <div className="me-sample">
      <span className="me-sample-title">Preview text</span>
      {fields.map(f => (
        <label key={f.key} className="me-sample-field">
          {fields.length > 1 && <span>{f.label}</span>}
          <input value={ed.fields[f.key] ?? ''} placeholder={f.label} aria-label={`Preview ${f.label}`} onChange={e => ed.setFields({ ...ed.fields, [f.key]: e.target.value })}/>
        </label>
      ))}
    </div>
  );
}
