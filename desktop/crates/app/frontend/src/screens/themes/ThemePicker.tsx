import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';
import { setItemTheme } from '../../api/themes';
import ThemeThumb from './ThemeThumb';
import { useThemeList } from './useThemeList';

type Props = { itemId: string; current?: string; title: string; onClose: () => void; onError: (message: string) => void; onEditThemes: () => void };

export default function ThemePicker({ itemId, current, title, onClose, onError, onEditThemes }: Props) {
  const themes = useThemeList(onError);
  async function choose(themeId: string | null) {
    try { await setItemTheme(itemId, themeId); onClose(); } catch (e) { onError(String(e)); }
  }
  return <Modal onDismiss={onClose}><section className="theme-picker" role="dialog" aria-modal="true" aria-label={`Text animation for ${title}`}>
    <header className="themes-head">
      <div className="themes-title"><h2>Text animation · {title}</h2><p>Animates this item's words on the projection. Plays when you cue it; each new line animates in.</p></div>
      <button autoFocus className="icon-button" aria-label="Close" onClick={onClose}><Icon name="close"/></button>
    </header>
    <div className="themes-grid" role="listbox" aria-label="Themes">
      <button className="theme-tile" role="option" aria-selected={!current} onClick={() => void choose(null)}><ThemeThumb theme={null}/><strong>None (plain slides)</strong></button>
      {themes.map(theme => <button key={theme.id} className="theme-tile" role="option" aria-selected={current === theme.id} onClick={() => void choose(theme.id)}>
        <ThemeThumb theme={theme}/><strong>{theme.name}</strong>
      </button>)}
    </div>
    <footer className="themes-foot"><button onClick={onEditThemes}><Icon name="edit"/><span>Edit themes…</span></button></footer>
  </section></Modal>;
}
