import type { ReactNode } from 'react';
import { defaultVideoOptions, type MediaFile, type VideoOptions } from '../../../api/models';
import { MediaThumb } from '../../../library/Thumbs';
import { ItemLayout } from '../ItemLayout';
import type { ContentChange, ContentOf } from './types';
import { t } from '../../../i18n';

type Props = { content: ContentOf<'media'>; media: MediaFile[]; title: ReactNode; notes: ReactNode; onContent: ContentChange };

export default function MediaItemEditor({ content, media, title, notes, onContent }: Props) {
  const file = media.find(m => m.id === content.mediaId);
  const path = file?.path ?? '';
  if (!file) return <ItemLayout preview={<div className="thumb"><span className="thumb-tile"><small>{t("Missing")}</small></span></div>} kindLabel="Media" title={title}><p className="field-hint">{t("This file is no longer in the library.")}</p>{notes}</ItemLayout>;
  if (file.kind === 'image' || file.kind === 'presentation') return <ItemLayout preview={<MediaThumb kind="image" path={path}/>} kindLabel="Image" title={title}><p className="field-hint">{t("Shown full screen on the projection, filled or fitted as set in Settings → Projection.")}</p>{notes}</ItemLayout>;
  const options = { ...defaultVideoOptions, ...content.options };
  const setOptions = (patch: Partial<VideoOptions>) => onContent(c => c.kind === 'media' ? { ...c, options: { ...defaultVideoOptions, ...c.options, ...patch } } : c);
  const seconds = (ms: number | null) => ms === null ? '' : String(Math.round(ms / 100) / 10);
  return <ItemLayout preview={<MediaThumb kind={file.kind} path={path}/>} kindLabel={file.kind === 'video' ? t("Video") : t("Audio")} title={title}>
    <div className="item-options">
      {file.kind === 'video' && <label className="setting-check"><input type="checkbox" checked={options.confidence} onChange={e => setOptions({ confidence: e.target.checked })}/>{t("Show on the confidence screen")} <small>{t("Muted")}</small></label>}
      <label className="setting-check"><input type="checkbox" checked={options.looping} onChange={e => setOptions({ looping: e.target.checked })}/>{t("Loop")} <small>{t("Repeat the clip until the next cue")}</small></label>
      <div className="item-option-row">
        <label>{t("Start")} <span className="unit-input"><input type="number" min="0" step="0.1" inputMode="decimal" aria-label={t("Start, seconds")} defaultValue={seconds(options.start_ms)} onChange={e => { const v = Number(e.target.value); if (Number.isFinite(v) && v >= 0) setOptions({ start_ms: Math.round(v * 1000) }); }}/>{t("s")}</span></label>
        <label>{t("End")} <span className="unit-input"><input type="number" min="0.1" step="0.1" inputMode="decimal" aria-label={t("End, seconds")} placeholder={t("Full length")} defaultValue={seconds(options.end_ms)} onChange={e => { const raw = e.target.value.trim(); const v = Number(raw); if (!raw) setOptions({ end_ms: null }); else if (Number.isFinite(v) && v > 0) setOptions({ end_ms: Math.round(v * 1000) }); }}/>{t("s")}</span></label>
        <label>{t("Speed")} <select aria-label={t("Speed")} value={options.rate_percent} onChange={e => setOptions({ rate_percent: Number(e.target.value) })}>{[50, 75, 90, 100, 110, 125, 150, 200].map(v => <option key={v} value={v}>{v / 100}×</option>)}</select></label>
      </div>
      <label className="item-range">{t("Volume")} <input type="range" min={0} max={100} value={options.volume} onChange={e => setOptions({ volume: Number(e.target.value) })}/><output>{options.volume}%</output></label>
    </div>
    {notes}
  </ItemLayout>;
}
