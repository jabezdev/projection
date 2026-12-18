import { useRef, useState } from 'react';
import type { SlideSection } from '../../../api/models';
import { Icon } from '../../../ui/Icons';
import { t } from '../../../i18n';

export default function SectionName({ section, onRename, onRemove }: { section: SlideSection; onRename: (name: string) => void; onRemove: () => void }) {
  const [draft, setDraft] = useState<string | null>(null);
  const cancelled = useRef(false);
  const commit = () => {
    const name = cancelled.current ? undefined : draft?.trim();
    cancelled.current = false;
    if (name && name !== section.name) onRename(name);
    setDraft(null);
  };
  return <div className="section-name">
    <input aria-label={t("Section name")} value={draft ?? section.name} onChange={e => setDraft(e.target.value)} onBlur={commit}
      onKeyDown={e => { if (e.key === 'Enter') e.currentTarget.blur(); if (e.key === 'Escape') { cancelled.current = true; e.currentTarget.blur(); } }}/>
    <button title={t("Remove this section (the slides stay)")} onClick={onRemove}><Icon name="close"/></button>
  </div>;
}
