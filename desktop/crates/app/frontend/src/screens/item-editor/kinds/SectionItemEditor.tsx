import type { ReactNode } from 'react';

type Props = { title?: string; notes: ReactNode; onTitle: (title: string) => void };

export default function SectionItemEditor({ title, notes, onTitle }: Props) {
  return <div className="item-layout section-editor">
    <label className="item-field item-title">Section name<input aria-label="Section name" value={title || ''} placeholder="Praise & Worship" onChange={e => onTitle(e.target.value)}/></label>
    <p className="field-hint">Groups the items below it, up to the next section. In the left column the section collapses as one, and cueing passes over its name.</p>
    {notes}
  </div>;
}
