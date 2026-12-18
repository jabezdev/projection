import { useState } from 'react';
import { newId, type EmphasisCue, type Section } from '../../api/models';
import { Icon } from '../../ui/Icons';
import { cueLabel } from '../../song/cues';
import { useThemeList } from '../themes/useThemeList';
import { anchorLabel, anchorOptions, type Anchor } from './anchors';
import CueDialog from './CueDialog';
import { t } from '../../i18n';

type Props = { sections: Section[]; cues: EmphasisCue[]; onChange: (cues: EmphasisCue[]) => void; anchor?: Anchor; onError: (message: string) => void };

export default function CueList({ sections, cues, onChange, anchor, onError }: Props) {
  const themes = useThemeList(onError);
  const [editing, setEditing] = useState<{ cue: EmphasisCue; isNew: boolean } | null>(null);
  const options = anchorOptions(sections);
  const add = () => setEditing({ isNew: true, cue: { id: newId(), themeId: themes[0]?.id ?? '', fields: {}, sectionId: anchor?.sectionId, slide: anchor?.slide ?? 0 } });
  const save = (cue: EmphasisCue) => { onChange(cues.some(c => c.id === cue.id) ? cues.map(c => c.id === cue.id ? cue : c) : [...cues, cue]); setEditing(null); };
  const remove = (id: string) => { onChange(cues.filter(c => c.id !== id)); setEditing(null); };
  return <div className="cue-list" aria-label={t("Emphasis graphics")}>
    <div className="cue-list-head"><span>{t("Graphics")}</span><small>{t("Stylized text you can show in the middle of the screen")}</small></div>
    {cues.map(cue => <button key={cue.id} className="cue-row" onClick={() => setEditing({ cue, isNew: false })}>
      <Icon name="sparkle"/>
      <span className="cue-row-main"><strong>{cueLabel(cue)}</strong><small>{anchorLabel(cue, options)}</small></span>
      <span className="cue-row-meta meta-list"><span>{themes.find(t => t.id === cue.themeId)?.name ?? t("No look")}</span>{cue.autoOutMs !== undefined && <span>{t("{v}s", { v: cue.autoOutMs / 1000 })}</span>}</span>
    </button>)}
    <button className="cue-add" onClick={add}><Icon name="plus"/><span>{anchor?.sectionId ? t("Add graphic on this slide") : t("Add graphic")}</span></button>
    {editing && <CueDialog cue={editing.cue} isNew={editing.isNew} options={options} onSave={save} onDelete={() => remove(editing.cue.id)} onClose={() => setEditing(null)} onError={onError}/>}
  </div>;
}
