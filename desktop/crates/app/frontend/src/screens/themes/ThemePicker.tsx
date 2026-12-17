import { useState } from 'react';
import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';
import ThemeThumb from './ThemeThumb';
import { isStageLayout, useThemeList } from './useThemeList';

type Props = { current?: string; onPick: (themeId: string) => void; onClose: () => void; onError: (message: string) => void; onEditThemes?: () => void };

export default function ThemePicker({ current, onPick, onClose, onError, onEditThemes }: Props) {
  const themes = useThemeList(onError).filter(t => !isStageLayout(t));
  const [hover, setHover] = useState<string | null>(null);
  return <Modal onDismiss={onClose}><section className="theme-picker" role="dialog" aria-modal="true" aria-label="Choose a graphic theme">
    <header className="themes-head">
      <div className="themes-title"><h2>Choose a look</h2><p>The theme decides how this graphic's text looks and animates in the middle of the screen. Point at a look to play it.</p></div>
      <button autoFocus className="icon-button" aria-label="Close" onClick={onClose}><Icon name="close"/></button>
    </header>
    <div className="themes-grid" role="listbox" aria-label="Themes">
      {themes.map(theme => <button key={theme.id} className="theme-tile" role="option" aria-selected={current === theme.id} onClick={() => onPick(theme.id)}
        onPointerEnter={() => setHover(theme.id)} onPointerLeave={() => setHover(null)} onFocus={() => setHover(theme.id)} onBlur={() => setHover(null)}>
        <ThemeThumb theme={theme} playing={hover ? hover === theme.id : current === theme.id}/><strong>{theme.name}</strong>
      </button>)}
      {!themes.length && <p className="themes-empty">No themes yet. Make one in the Themes window.</p>}
    </div>
    {onEditThemes && <footer className="themes-foot"><button onClick={onEditThemes}><Icon name="edit"/><span>Edit themes…</span></button></footer>}
  </section></Modal>;
}
