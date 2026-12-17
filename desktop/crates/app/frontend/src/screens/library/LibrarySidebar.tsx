import { useState } from 'react';
import type { Entry } from './entries';
import type { Group, View } from './views';

type Props = { views: View[]; entries: Entry[]; active: string; onPick: (id: string) => void; canFile: boolean; onNewCollection: (name: string) => void };

const groups: [Group, string][] = [['library', 'Library'], ['smart', 'Smart lists'], ['songbooks', 'Songbooks'], ['collections', 'Collections']];

export default function LibrarySidebar({ views, entries, active, onPick, canFile, onNewCollection }: Props) {
  const [naming, setNaming] = useState<string | null>(null);
  const save = () => { const name = naming?.trim(); if (name) onNewCollection(name); setNaming(null); };
  return <nav className="library-sidebar" aria-label="Library lists">
    {groups.filter(([group]) => group !== 'songbooks' || views.some(v => v.group === group)).map(([group, label]) => <section key={group}>
      <h3>{label}</h3>
      {views.filter(v => v.group === group).map(view => <button key={view.id} aria-pressed={active === view.id} onClick={() => onPick(view.id)}>
        <span>{view.label}</span><small>{entries.filter(view.test).length}</small>
      </button>)}
      {group === 'collections' && !views.some(v => v.group === 'collections') && <p>Nothing filed yet.</p>}
    </section>)}
    {naming === null
      ? <button className="library-new-collection" disabled={!canFile} title={canFile ? 'Put the selected item in a new collection' : 'Select an item first'} onClick={() => setNaming('')}>+ New collection</button>
      : <form className="library-new-collection" onSubmit={e => { e.preventDefault(); save(); }}><input autoFocus aria-label="Collection name" placeholder="Collection name" value={naming} onChange={e => setNaming(e.target.value)} onBlur={save} onKeyDown={e => { if (e.key === 'Escape') { e.stopPropagation(); setNaming(null); } }}/></form>}
  </nav>;
}
