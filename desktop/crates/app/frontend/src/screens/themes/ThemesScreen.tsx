import { useEffect, useState } from 'react';
import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';
import type { Theme } from '../../api/motion';
import { deleteTheme, listThemes, newTheme, saveTheme } from '../../api/themes';

type Props = { confirm: (message: string, action: string) => Promise<boolean>; onEdit: (theme: Theme) => void; onClose: () => void; reload: number };

export default function ThemesScreen({ confirm, onEdit, onClose, reload }: Props) {
  const [themes, setThemes] = useState<Theme[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [renaming, setRenaming] = useState<string | null>(null);
  const [name, setName] = useState('');
  const [error, setError] = useState('');
  const current = themes.find(t => t.id === selected) ?? null;
  const refresh = () => listThemes().then(setThemes).catch(e => setError(String(e)));
  useEffect(() => { void refresh(); }, [reload]);
  async function act(work: () => Promise<unknown>) { setError(''); try { await work(); await refresh(); } catch (e) { setError(String(e)); } }
  const create = (source?: Theme) => act(async () => {
    const theme = newTheme(source ? `${source.name} copy` : 'New theme', source);
    await saveTheme(theme); setSelected(theme.id);
  });
  const rename = (theme: Theme) => act(async () => {
    const title = name.trim();
    setRenaming(null);
    if (title && title !== theme.name) await saveTheme({ ...theme, name: title, motion: theme.motion && { ...theme.motion, name: title } });
  });
  const remove = (theme: Theme) => act(async () => {
    if (!(await confirm(`Delete the theme “${theme.name}”? Items using it fall back to the default look.`, 'Delete theme'))) return;
    await deleteTheme(theme.id); setSelected(null);
  });

  return <Modal onDismiss={onClose}><section className="themes-modal" role="dialog" aria-modal="true" aria-label="Themes">
    <header className="themes-head"><h2>Themes</h2><span className="grow"/>
      <button onClick={() => void create()}><Icon name="plus"/>Blank theme</button>
      <button className="icon-button" aria-label="Close themes" onClick={onClose}><Icon name="close"/></button>
    </header>
    {error && <p role="alert" className="ui-error">{error}</p>}
    <div className="themes-grid">
      {themes.map(theme => <div key={theme.id} className={`theme-tile${selected === theme.id ? ' is-selected' : ''}`}>
        <button className="theme-tile-main" aria-pressed={selected === theme.id} onClick={() => setSelected(theme.id)} onDoubleClick={() => onEdit(theme)}>
          <span className="theme-tile-art"><Icon name="theme"/></span>
          {renaming === theme.id
            ? <input autoFocus aria-label="Theme name" value={name} onClick={e => e.stopPropagation()} onChange={e => setName(e.target.value)} onBlur={() => void rename(theme)} onKeyDown={e => { if (e.key === 'Enter') void rename(theme); if (e.key === 'Escape') setRenaming(null); }}/>
            : <strong>{theme.name}</strong>}
          <small>{theme.motion?.layers?.length ?? 0} layers</small>
        </button>
      </div>)}
      {!themes.length && <p className="themes-empty">No themes yet. Create a blank theme to start.</p>}
    </div>
    <footer className="themes-foot">
      <button disabled={!current} onClick={() => current && onEdit(current)}><Icon name="edit"/>Open editor</button>
      <button disabled={!current} onClick={() => current && void create(current)}><Icon name="copy"/>Duplicate</button>
      <button disabled={!current} onClick={() => { if (current) { setName(current.name); setRenaming(current.id); } }}>Rename</button>
      <button className="danger" disabled={!current} onClick={() => current && void remove(current)}><Icon name="trash"/>Delete</button>
    </footer>
  </section></Modal>;
}
