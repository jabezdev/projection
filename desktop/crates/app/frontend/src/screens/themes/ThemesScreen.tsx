import { useState } from 'react';
import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';
import type { Theme } from '../../api/motion';
import { deleteTheme, newTheme, saveTheme } from '../../api/themes';
import ThemeTile from './ThemeTile';
import { themesChanged, useThemeList } from './useThemeList';
import { t } from '../../i18n';

type Props = { confirm: (message: string, action: string) => Promise<boolean>; onEdit: (theme: Theme) => void; onClose: () => void };

export default function ThemesScreen({ confirm, onEdit, onClose }: Props) {
  const [error, setError] = useState('');
  const themes = useThemeList(setError);
  const [selected, setSelected] = useState<string | null>(null);
  const [renaming, setRenaming] = useState<string | null>(null);
  const [name, setName] = useState('');
  const current = themes.find(t => t.id === selected) ?? null;
  async function act(work: () => Promise<unknown>) { setError(''); try { await work(); themesChanged(); } catch (e) { setError(String(e)); } }
  const create = (source?: Theme) => act(async () => {
    const theme = newTheme(source ? `${source.name} copy` : t("New theme"), source);
    await saveTheme(theme); setSelected(theme.id);
  });
  const rename = (theme: Theme) => act(async () => {
    const title = name.trim();
    setRenaming(null);
    if (title && title !== theme.name) await saveTheme({ ...theme, name: title, motion: theme.motion && { ...theme.motion, name: title } });
  });
  const remove = (theme: Theme) => act(async () => {
    if (!(await confirm(t("Delete the theme “{name}”? Graphics that use it stop showing until you pick another look.", { name: theme.name }), t("Delete theme")))) return;
    await deleteTheme(theme.id); setSelected(null);
  });

  return <Modal onDismiss={onClose}><section className="themes-modal" role="dialog" aria-modal="true" aria-label={t("Graphic themes")}>
    <header className="themes-head">
      <div className="themes-title"><h2>{t("Graphic themes")}</h2><p>{t("A theme is the look and animation of an emphasis graphic: big stylized text in the middle of the screen, under the lyrics. Add graphics to a song in its editor.")}</p></div>
      <button className="icon-button" aria-label={t("Close themes")} onClick={onClose}><Icon name="close"/></button>
    </header>
    <div className="themes-bar">
      <button onClick={() => void create()}><Icon name="plus"/><span>{t("New theme")}</span></button>
      <button disabled={!current} onClick={() => current && onEdit(current)}><Icon name="edit"/><span>{t("Edit")}</span></button>
      <button disabled={!current} onClick={() => current && void create(current)}><Icon name="copy"/><span>{t("Duplicate")}</span></button>
      <button disabled={!current} onClick={() => { if (current) { setName(current.name); setRenaming(current.id); } }}><Icon name="text"/><span>{t("Rename")}</span></button>
      <button className="danger" disabled={!current} onClick={() => current && void remove(current)}><Icon name="trash"/><span>{t("Delete")}</span></button>
    </div>
    {error && <p role="alert" className="ui-error">{error}</p>}
    <div className="themes-grid" role="listbox" aria-label={t("Themes")}>
      {themes.map(theme => <ThemeTile key={theme.id} theme={theme} selected={selected === theme.id} renaming={renaming === theme.id} name={name} onName={setName}
        onSelect={() => setSelected(theme.id)} onOpen={() => onEdit(theme)} onRename={() => void rename(theme)} onCancel={() => setRenaming(null)}/>)}
      {!themes.length && <p className="themes-empty">{t("No themes yet. Choose New theme to make one.")}</p>}
    </div>
    <footer className="themes-hint">{t("Double-click a theme to edit its animation.")}</footer>
  </section></Modal>;
}
