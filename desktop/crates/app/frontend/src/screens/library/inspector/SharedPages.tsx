import { useState } from 'react';
import type { Service } from '../../../api/models';
import { isPast } from '../../../api/models';

const date = (ms: number) => new Date(ms).toLocaleDateString(undefined, { weekday: 'short', day: 'numeric', month: 'short', year: 'numeric' });

export function UsedIn({ services }: { services: Service[] }) {
  if (!services.length) return <p className="empty-panel">Not used in any service yet.</p>;
  const sorted = [...services].sort((a, b) => b.scheduledAtMs - a.scheduledAtMs);
  return <ul className="library-list">{sorted.map(s => <li key={s.id}><strong>{s.title}</strong><span>{date(s.scheduledAtMs)}</span><small>{isPast(s) ? 'Past' : 'Upcoming'}</small></li>)}</ul>;
}

export function Collections({ tags, all, busy, onChange }: { tags: string[]; all: string[]; busy: boolean; onChange: (tags: string[]) => void }) {
  const [name, setName] = useState('');
  const toggle = (tag: string, on: boolean) => onChange(on ? [...tags, tag] : tags.filter(t => t !== tag));
  const add = () => { const n = name.trim(); if (n && !tags.includes(n)) onChange([...tags, n]); setName(''); };
  return <div className="library-collections">
    {all.map(tag => <label key={tag} className="setting-check"><input type="checkbox" disabled={busy} checked={tags.includes(tag)} onChange={e => toggle(tag, e.target.checked)}/>{tag}</label>)}
    {!all.length && <p className="field-hint">No collections yet.</p>}
    <form className="seam-row" onSubmit={e => { e.preventDefault(); add(); }}><input aria-label="New collection" placeholder="New collection" value={name} onChange={e => setName(e.target.value)}/><button disabled={busy || !name.trim()}>Add</button></form>
  </div>;
}
