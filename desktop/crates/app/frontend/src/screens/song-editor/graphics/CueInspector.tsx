import { useState } from 'react';
import type { CueEffect, CueUnit, EmphasisCue } from '../../../api/models';
import type { Theme } from '../../../api/motion';
import { Icon } from '../../../ui/Icons';
import ThemePicker from '../../themes/ThemePicker';
import { cleanEffects, effectChoices } from '../../../song/cueEffects';
import type { Step } from './steps';
import { t } from '../../../i18n';

type Props = { cue: EmphasisCue; theme: Theme | null; step?: Step; line: number; onChange: (cue: EmphasisCue) => void; onDelete: () => void; onError: (message: string) => void };

const lengths = [0.3, 0.6, 1, 1.5];
const holds: [string, number | undefined][] = [[t("Until taken out"), undefined], [t("4 s"), 4000], [t("6 s"), 6000], [t("8 s"), 8000], [t("12 s"), 12000]];
const units: [string, CueUnit | null][] = [[t("Line"), 'line'], [t("Slide"), 'slide'], [t("Section"), 'section'], [t("Not placed"), null]];

export default function CueInspector({ cue, theme, step, line, onChange, onDelete, onError }: Props) {
  const [picking, setPicking] = useState(false);
  const set = (patch: Partial<EmphasisCue>) => onChange({ ...cue, ...patch });
  const fields = theme?.motion?.fields ?? [];
  const unit = cue.sectionId ? cue.unit ?? 'slide' : null;
  const effect = (phase: 'in' | 'hold' | 'out', next: CueEffect | undefined) => set({ effects: cleanEffects({ ...cue.effects, [phase]: next }) });
  const place = (to: CueUnit | null) => {
    if (!to) return set({ sectionId: undefined, unit: undefined, line: undefined, occurrence: undefined });
    const section = cue.sectionId ?? step?.section.id;
    if (!section) return;
    set({ sectionId: section, unit: to === 'slide' ? undefined : to, slide: cue.sectionId ? cue.slide : step?.slide ?? 0, line: to === 'line' ? cue.line ?? line : undefined });
  };
  const phaseRow = (phase: 'in' | 'hold' | 'out', label: string) => {
    const current = cue.effects?.[phase];
    return <div className="cue-phase">
      <b>{label}</b>
      <select aria-label={t("{label} effect", { label })} value={current?.kind ?? ''} onChange={e => effect(phase, e.target.value ? { kind: e.target.value, ms: current?.ms ?? 600 } : undefined)}>{effectChoices[phase].map(c => <option key={c.kind} value={c.kind}>{c.label}</option>)}</select>
      {phase !== 'hold' && current && current.kind !== 'cut' && <div className="seam-row" role="group" aria-label={t("{label} length", { label })}>{lengths.map(s => <button key={s} aria-pressed={current.ms === s * 1000} onClick={() => effect(phase, { ...current, ms: s * 1000 })}>{t("{s}s", { s })}</button>)}</div>}
    </div>;
  };
  return <aside className="cue-inspector" aria-label={t("Cue settings")}>
    <header><strong>{t("Graphic")}</strong><button className="danger-action" onClick={onDelete}><Icon name="trash"/>{t("Delete")}</button></header>
    <button className="cue-preset" onClick={() => setPicking(true)}><small>{t("Preset")}</small><strong>{theme?.name ?? t("Choose a theme…")}</strong><Icon name="chevron"/></button>
    {fields.map((field, i) => <label key={field.key} className="song-field">{field.label}<textarea rows={2} autoFocus={i === 0 && !Object.values(cue.fields).some(Boolean)} placeholder={field.default} value={cue.fields[field.key] ?? ''} onChange={e => set({ fields: { ...cue.fields, [field.key]: e.target.value } })}/></label>)}
    {theme && !fields.length && <p className="field-hint">{t("This theme has no text fields.")}</p>}
    <section className="cue-group"><span className="label-text">{t("Animation")}</span>
      {phaseRow('in', t("In"))}
      {phaseRow('hold', t("Hold"))}
      <div className="cue-phase"><b>{t("Stays")}</b><select aria-label={t("How long it stays")} value={String(cue.autoOutMs ?? '')} onChange={e => set({ autoOutMs: e.target.value ? Number(e.target.value) : undefined })}>{holds.map(([l, ms]) => <option key={l} value={ms ?? ''}>{l}</option>)}</select></div>
      {phaseRow('out', t("Out"))}
    </section>
    <section className="cue-group"><span className="label-text">{t("When")}</span>
      <div className="seam-row" role="group" aria-label={t("Placed on")}>{units.map(([l, u]) => <button key={l} aria-pressed={unit === u} disabled={!!u && !cue.sectionId && !step} onClick={() => place(u)}>{l}</button>)}</div>
      {cue.sectionId && <>
        <div className="seam-row" role="group" aria-label={t("Fire")}><button aria-pressed={!!cue.auto} onClick={() => set({ auto: true })}>{t("Automatically")}</button><button aria-pressed={!cue.auto} onClick={() => set({ auto: undefined })}>{t("By hand")}</button></div>
        <p className="field-hint">{cue.auto ? t("Fires by itself when its spot is shown.") : t("Sits on its spot as a reminder. The operator fires it with its button or the Graphics key.")}</p>
        <label className="setting-check"><input type="checkbox" checked={cue.occurrence === undefined} onChange={e => set({ occurrence: e.target.checked ? undefined : step && step.section.id === cue.sectionId ? step.occurrence : 0 })}/>{t("Every time this part is sung")}</label>
        {step && <button onClick={() => set({ sectionId: step.section.id, slide: step.slide, line: unit === 'line' ? line : undefined, occurrence: cue.occurrence === undefined ? undefined : step.occurrence })}>{t("Move to the shown slide")}</button>}
      </>}
      {!cue.sectionId && <p className="field-hint">{t("Not placed: the operator can fire it at any moment. Pick Line, Slide or Section, or click a spot on the timeline, to place it.")}</p>}
    </section>
    {picking && <ThemePicker current={cue.themeId} onPick={id => { set({ themeId: id }); setPicking(false); }} onClose={() => setPicking(false)} onError={onError}/>}
  </aside>;
}
