import { useEffect, useState } from 'react';
import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';
import type { Theme } from '../../api/motion';
import { listThemes, setItemTheme } from '../../api/themes';

type Props = { itemId: string; current?: string; title: string; onClose: () => void; onError: (message: string) => void };

export default function ThemePicker({ itemId, current, title, onClose, onError }: Props) {
  const [themes, setThemes] = useState<Theme[]>([]);
  useEffect(() => { void listThemes().then(setThemes).catch(e => onError(String(e))); }, []);
  async function choose(themeId: string | null) {
    try { await setItemTheme(itemId, themeId); onClose(); } catch (e) { onError(String(e)); }
  }
  return <Modal onDismiss={onClose}><section className="theme-picker" role="dialog" aria-modal="true" aria-label={`Theme for ${title}`}>
    <header className="themes-head"><h2>Theme for {title}</h2><span className="grow"/><button autoFocus className="icon-button" aria-label="Close" onClick={onClose}><Icon name="close"/></button></header>
    <div className="theme-picker-list" role="listbox" aria-label="Themes">
      <button role="option" aria-selected={!current} onClick={() => void choose(null)}>Default look</button>
      {themes.map(theme => <button key={theme.id} role="option" aria-selected={current === theme.id} onClick={() => void choose(theme.id)}><Icon name="theme"/>{theme.name}</button>)}
    </div>
  </section></Modal>;
}
