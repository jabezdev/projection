import { useEffect, useRef, useState } from 'react';
import { Icon } from '../../ui/Icons';
import { type MediaFile } from '../../api/models';
import { Background } from '../../song/SlidePreview';
import { backgroundChoices, backgroundName } from '../../output/preview';
import { backgroundPath } from '../../api/resolve';
import { t } from '../../i18n';

export default function BackgroundButton({ value, backgrounds, onChange }: { value: string; backgrounds: MediaFile[]; onChange: (value: string) => void }) {
  const [open, setOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const away = (e: PointerEvent) => { if (!root.current?.contains(e.target as Node)) setOpen(false); };
    const escape = (e: KeyboardEvent) => { if (e.key === 'Escape') { e.stopPropagation(); setOpen(false); } };
    document.addEventListener('pointerdown', away);
    document.addEventListener('keydown', escape, true);
    return () => { document.removeEventListener('pointerdown', away); document.removeEventListener('keydown', escape, true); };
  }, [open]);
  const current = backgroundName(value, backgrounds);
  return <div className="background-button-wrap" ref={root}>
    <button className="background-button" aria-haspopup="dialog" aria-expanded={open} onClick={() => setOpen(!open)}>
      <span className="thumb">{value ? <Background path={backgroundPath(value, backgrounds)} fit="cover"/> : <span className="thumb-tile">{t("None")}</span>}</span>
      <span className="background-button-text"><strong>{current.name}</strong><small>{current.kind}</small></span>
      <Icon name="chevron"/>
    </button>
    {open && <div className="background-popover" role="dialog" aria-label={t("Choose a background")} data-covers-monitors="">
      {backgroundChoices(backgrounds).map(group => <section key={group.group}><h3>{group.group}</h3><div className="background-grid">
        {group.items.map(choice => <button key={choice.value || 'none'} aria-pressed={choice.value === value} onClick={() => { onChange(choice.value); setOpen(false); }}>
          <span className="thumb">{choice.path ? <Background path={choice.path} fit="cover"/> : <span className="thumb-tile">{t("None")}</span>}</span>
          <span>{choice.name}</span>
        </button>)}
      </div></section>)}
      {!backgrounds.some(m => m.kind !== 'audio') && <p className="field-hint">{t("Import images or videos in the Library to use them as backgrounds.")}</p>}
    </div>}
  </div>;
}
