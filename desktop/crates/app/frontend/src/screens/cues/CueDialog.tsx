import { useState } from 'react';
import type { EmphasisCue } from '../../api/models';
import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';
import ThemePicker from '../themes/ThemePicker';
import ThemeThumb from '../themes/ThemeThumb';
import { useThemeList } from '../themes/useThemeList';
import { anchorKey, type AnchorOption } from './anchors';

type Props = { cue: EmphasisCue; isNew: boolean; options: AnchorOption[]; onSave: (cue: EmphasisCue) => void; onDelete: () => void; onClose: () => void; onError: (message: string) => void };

export default function CueDialog({ cue, isNew, options, onSave, onDelete, onClose, onError }: Props) {
  const [draft, setDraft] = useState(cue);
  const [picking, setPicking] = useState(false);
  const [hover, setHover] = useState(false);
  const themes = useThemeList(onError);
  const theme = themes.find(t => t.id === draft.themeId) ?? null;
  const fields = (theme?.motion?.fields ?? []).filter(f => !f.fixed);
  const set = (patch: Partial<EmphasisCue>) => setDraft(d => ({ ...d, ...patch }));
  const setField = (key: string, value: string) => set({ fields: { ...draft.fields, [key]: value } });
  const auto = draft.autoOutMs !== undefined;
  const ready = !!theme && Object.values(draft.fields).some(v => v.trim());
  return <Modal onDismiss={onClose}><section className="cue-dialog" role="dialog" aria-modal="true" aria-label={isNew ? 'New graphic' : 'Edit graphic'}>
    <header className="themes-head">
      <div className="themes-title"><h2>{isNew ? 'New graphic' : 'Edit graphic'}</h2><p>Shown big in the middle of the screen, under the lyrics. Press its button under the line to bring it in and again to take it out.</p></div>
      <button className="icon-button" aria-label="Close" onClick={onClose}><Icon name="close"/></button>
    </header>
    <div className="cue-dialog-body">
      <button className="cue-look" onClick={() => setPicking(true)} title="Choose the look" onPointerEnter={() => setHover(true)} onPointerLeave={() => setHover(false)}>
        <ThemeThumb theme={theme} fields={draft.fields} playing={hover}/>
        <span><small>Look</small><strong>{theme?.name ?? 'Choose a look…'}</strong></span>
      </button>
      <div className="cue-form">
        {fields.map((field, index) => <label key={field.key} className="song-field">{field.label}
          <textarea rows={2} autoFocus={index === 0} placeholder={field.default} value={draft.fields[field.key] ?? ''} onChange={e => setField(field.key, e.target.value)}/>
        </label>)}
        {theme && !fields.length && <p className="cue-note">This look has no text fields. Add one in the theme editor.</p>}
        <label className="song-field">Button goes under
          <select value={anchorKey(draft)} onChange={e => { const o = options.find(x => x.key === e.target.value); set({ sectionId: o?.sectionId, slide: o?.slide ?? 0 }); }}>
            <option value="">Not tied to a line (top of the song)</option>
            {options.map(o => <option key={o.key} value={o.key}>{o.label}</option>)}
          </select>
        </label>
        <div className="cue-auto">
          <label><input type="checkbox" checked={auto} onChange={e => set({ autoOutMs: e.target.checked ? 4000 : undefined })}/>Take out by itself after</label>
          <input type="number" min={0.5} step={0.5} disabled={!auto} aria-label="Seconds on screen" value={auto ? draft.autoOutMs! / 1000 : 4} onChange={e => set({ autoOutMs: Math.max(500, Math.round(Number(e.target.value) * 1000) || 500) })}/>
          <span>seconds</span>
        </div>
      </div>
    </div>
    <footer className="cue-dialog-foot">
      {!isNew && <button className="danger" onClick={onDelete}><Icon name="trash"/><span>Delete</span></button>}
      <span className="grow"/>
      <button onClick={onClose}>Cancel</button>
      <button className="primary" disabled={!ready} title={ready ? '' : 'Pick a look and type some text'} onClick={() => onSave({ ...draft, fields: Object.fromEntries(Object.entries(draft.fields).filter(([key, v]) => v.trim() && fields.some(f => f.key === key))) })}>Done</button>
    </footer>
    {picking && <ThemePicker current={draft.themeId} onPick={id => { set({ themeId: id }); setPicking(false); }} onClose={() => setPicking(false)} onError={onError}/>}
  </section></Modal>;
}
