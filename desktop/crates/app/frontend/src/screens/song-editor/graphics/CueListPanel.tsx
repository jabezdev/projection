import type { EmphasisCue, Section } from '../../../api/models';
import { Icon } from '../../../ui/Icons';
import { cueLabelOf, whereLabel } from './steps';
import { t } from '../../../i18n';

type Props = { cues: EmphasisCue[]; sections: Section[]; selected: string | null; onSelect: (cue: EmphasisCue) => void; onAdd: () => void };

export default function CueListPanel({ cues, sections, selected, onSelect, onAdd }: Props) {
  const placed = cues.filter(c => c.sectionId);
  const loose = cues.filter(c => !c.sectionId);
  const row = (cue: EmphasisCue, n: number) => <button key={cue.id} className="cue-row-item" aria-pressed={selected === cue.id} onClick={() => onSelect(cue)}>
    <b>{n}</b>
    <span><strong>{cueLabelOf(cue)}</strong><small>{whereLabel(cue, sections)}</small></span>
    <em>{!cue.sectionId ? t("loose") : cue.auto ? t("▼ auto") : t("◆ by hand")}</em>
  </button>;
  return <aside className="cue-list-panel" aria-label={t("Graphic cues")}>
    <header><span className="label-text">{t("Cues")}</span><button onClick={onAdd}><Icon name="plus"/>{t("Cue")}</button></header>
    <div>
      {placed.map((cue, i) => row(cue, i + 1))}
      {loose.length > 0 && <p className="label-text cue-list-loose">{t("Not placed")}</p>}
      {loose.map((cue, i) => row(cue, placed.length + i + 1))}
      {!cues.length && <p className="empty-panel">{t("No graphics yet. Add a cue, then place it on the timeline.")}</p>}
    </div>
    <p className="field-hint">{t("Cues marked ◆ or loose wait for the operator’s Graphics key. ▼ cues fire when their line, slide or section is shown.")}</p>
  </aside>;
}
