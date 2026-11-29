import type { ReactNode } from 'react';

export function NotesField({ value, onChange }: { value?: string; onChange: (value: string | undefined) => void }) {
  return <label className="item-field item-notes">Notes <small>For the team, never shown on the outputs</small>
    <textarea aria-label="Item notes" rows={3} value={value ?? ''} placeholder="Cues, who leads it, anything to remember" onChange={e => onChange(e.target.value || undefined)}/>
  </label>;
}

export function ItemLayout({ preview, kindLabel, title, children }: { preview: ReactNode; kindLabel: string; title: ReactNode; children: ReactNode }) {
  return <div className="item-layout" role="group" aria-label={kindLabel}>
    <div className="item-layout-top"><div className="item-preview">{preview}</div><div className="item-layout-head">{title}</div></div>
    {children}
  </div>;
}
