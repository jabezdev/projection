import { useState } from 'react';
import type { Theme } from '../../api/motion';
import ThemeThumb from './ThemeThumb';
import { t } from '../../i18n';

type Props = { theme: Theme; selected: boolean; renaming: boolean; name: string; onName: (name: string) => void; onSelect: () => void; onOpen: () => void; onRename: () => void; onCancel: () => void };

export default function ThemeTile({ theme, selected, renaming, name, onName, onSelect, onOpen, onRename, onCancel }: Props) {
  const [hover, setHover] = useState(false);
  return <div className="theme-tile" role="option" aria-selected={selected} tabIndex={0} onClick={onSelect} onDoubleClick={onOpen} onPointerEnter={() => setHover(true)} onPointerLeave={() => setHover(false)}
    onKeyDown={e => { if (e.target === e.currentTarget && e.key === 'Enter') onOpen(); }}>
    <ThemeThumb theme={theme} playing={hover || selected}/>
    {renaming
      ? <input autoFocus aria-label={t("Theme name")} value={name} onClick={e => e.stopPropagation()} onChange={e => onName(e.target.value)} onBlur={onRename}
          onKeyDown={e => { if (e.key === 'Enter') onRename(); if (e.key === 'Escape') { e.stopPropagation(); onCancel(); } }}/>
      : <strong>{theme.name}</strong>}
  </div>;
}
