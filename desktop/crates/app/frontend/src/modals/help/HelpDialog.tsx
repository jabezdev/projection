import { useMemo, useState } from 'react';
import type { InputBindings } from '../../api/input';
import Modal from '../../ui/modal/Modal';
import { Icon } from '../../ui/Icons';
import { searchTopics, shortcutsMatch } from './helpSearch';
import { shortcutRows } from './shortcutRows';
import { SHORTCUTS_ID, TOPICS } from './topics';
import type { Block } from './helpTypes';

type Props = { bindings: InputBindings | null; topic?: string; onSetup: () => void; onClose: () => void };

function Blocks({ blocks }: { blocks: Block[] }) {
  return <>{blocks.map((block, index) => 'p' in block ? <p key={index}>{block.p}</p> : 'h' in block ? <h4 key={index}>{block.h}</h4> : <ul key={index}>{block.ul.map(line => <li key={line}>{line}</li>)}</ul>)}</>;
}

export default function HelpDialog({ bindings, topic, onSetup, onClose }: Props) {
  const [query, setQuery] = useState('');
  const [selected, setSelected] = useState(topic ?? TOPICS[0].id);
  const matches = useMemo(() => searchTopics(query, TOPICS), [query]);
  const rows = useMemo(() => shortcutRows(bindings), [bindings]);
  const current = TOPICS.find(entry => entry.id === selected);
  const groups = [...new Set(matches.map(entry => entry.group))];
  const showShortcuts = shortcutsMatch(query);
  return <Modal onDismiss={onClose}>
    <section className="help-dialog" role="dialog" aria-modal="true" aria-labelledby="help-title">
      <header className="surface-header"><div><h2 id="help-title">Help</h2></div><button className="icon-button" aria-label="Close help" onClick={onClose}><Icon name="close"/></button></header>
      <div className="help-body">
        <nav className="help-nav" aria-label="Help topics">
          <input autoFocus type="search" aria-label="Search help" placeholder="Search help" value={query} onChange={e => setQuery(e.target.value)}/>
          {showShortcuts && <button aria-current={selected === SHORTCUTS_ID || undefined} onClick={() => setSelected(SHORTCUTS_ID)}>Keyboard shortcuts</button>}
          {groups.map(group => <section key={group} aria-label={group}><h3>{group}</h3>
            {matches.filter(entry => entry.group === group).map(entry => <button key={entry.id} aria-current={selected === entry.id || undefined} onClick={() => setSelected(entry.id)}>{entry.title}</button>)}
          </section>)}
          {!matches.length && !showShortcuts && <p role="status">No help topic matches “{query}”.</p>}
        </nav>
        <article className="help-article" tabIndex={-1} aria-live="polite">
          {selected === SHORTCUTS_ID
            ? <><h3>Keyboard shortcuts</h3><p>Keys that work while the control window is focused and no dialog is open. Change them in Settings, Controls.</p>
              <dl className="help-keys">{rows.map(row => <div key={row.label}><dt>{row.label}</dt><dd>{row.keys.map(key => <kbd key={key}>{key}</kbd>)}</dd></div>)}</dl></>
            : current && <><h3>{current.title}</h3><Blocks blocks={current.body}/></>}
        </article>
      </div>
      <footer className="help-foot"><button onClick={onSetup}>Open the setup checklist</button></footer>
    </section>
  </Modal>;
}
