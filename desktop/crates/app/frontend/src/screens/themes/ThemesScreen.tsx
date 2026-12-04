import { useState } from 'react';
import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';
import type { Theme } from '../../api/motion';
import { deleteTheme, newTheme, saveTheme, setItemTheme } from '../../api/themes';
import ThemeTile from './ThemeTile';
import { themesChanged, useThemeList } from './useThemeList';

type LiveItem = { id: string; title: string };
type Props = { confirm: (message: string, action: string) => Promise<boolean>; onEdit: (theme: Theme) => void; onClose: () => void; liveItem?: LiveItem | null };

export default function ThemesScreen({ confirm, onEdit, onClose, liveItem }: Props) {
  const [error, setError] = useState('');
  const themes = useThemeList(setError);
  const [selected, setSelected] = useState<string | null>(null);
  const [renaming, setRenaming] = useState<string | null>(null);
  const [name, setName] = useState('');
  const current = themes.find(t => t.id === selected) ?? null;
  async function act(work: () => Promise<unknown>) { setError(''); try { await work(); themesChanged(); } catch (e) { setError(String(e)); } }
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
    if (!(await confirm(`Delete the theme “${theme.name}”? Items using it go back to plain slides.`, 'Delete theme'))) return;
    await deleteTheme(theme.id); setSelected(null);
  });

  return <Modal onDismiss={onClose}><section className="themes-modal" role="dialog" aria-modal="true" aria-label="Text animation themes">
    <header className="themes-head">
      <div className="themes-title"><h2>Text animation themes</h2><p>A theme animates an item's words on the projection. Apply one from an item's theme chip or its “…” menu.</p></div>
      <button className="icon-button" aria-label="Close themes" onClick={onClose}><Icon name="close"/></button>
    </header>
    <div className="themes-bar">
      <button onClick={() => void create()}><Icon name="plus"/><span>New theme</span></button>
      <button disabled={!current} onClick={() => current && onEdit(current)}><Icon name="edit"/><span>Edit</span></button>
      <button disabled={!current} onClick={() => current && void create(current)}><Icon name="copy"/><span>Duplicate</span></button>
      <button disabled={!current} onClick={() => { if (current) { setName(current.name); setRenaming(current.id); } }}><Icon name="text"/><span>Rename</span></button>
      <button className="danger" disabled={!current} onClick={() => current && void remove(current)}><Icon name="trash"/><span>Delete</span></button>
      <span className="grow"/>
      {liveItem && <button disabled={!current} title={`Use on “${liveItem.title}”`} onClick={() => current && void act(() => setItemTheme(liveItem.id, current.id))}><Icon name="theme"/><span>Use on live item</span></button>}
    </div>
    {error && <p role="alert" className="ui-error">{error}</p>}
    <div className="themes-grid" role="listbox" aria-label="Themes">
      {themes.map(theme => <ThemeTile key={theme.id} theme={theme} selected={selected === theme.id} renaming={renaming === theme.id} name={name} onName={setName}
        onSelect={() => setSelected(theme.id)} onOpen={() => onEdit(theme)} onRename={() => void rename(theme)} onCancel={() => setRenaming(null)}/>)}
      {!themes.length && <p className="themes-empty">No themes yet. Choose New theme to make one.</p>}
    </div>
    <footer className="themes-hint">Double-click a theme to edit its animation.</footer>
  </section></Modal>;
}
