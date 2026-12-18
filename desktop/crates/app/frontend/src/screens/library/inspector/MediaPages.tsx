import { useState } from 'react';
import { Icon } from '../../../ui/Icons';
import { mediaSource } from '../../../library/media';
import { defaultVideoOptions, type MediaFile, type VideoOptions } from '../../../api/models';
import { MediaThumb } from '../../../library/Thumbs';
import { isVideoPath } from '../../../output/preview';
import { useVideoPoster } from '../../../library/useVideoPoster';
import { fileName } from '../../../library/search';
import { kindName } from '../entries';
import { t } from '../../../i18n';

export function Player({ media, missing }: { media: MediaFile; missing: boolean }) {
  const path = media.path ?? '';
  const poster = useVideoPoster(media.kind === 'video' ? path : '');
  if (missing) return <p className="empty-panel">{t("This file is missing. Use “Find them in a folder…” under Missing files.")}</p>;
  if (media.kind === 'audio') return <div className="library-audio"><Icon name="audio"/><audio controls src={mediaSource(path)} preload="none"/></div>;
  if (media.kind === 'video' || isVideoPath(path)) return <video className="library-player" controls muted src={mediaSource(path)} poster={poster || undefined} preload="metadata"/>;
  return <div className="library-player"><MediaThumb kind="image" path={path}/></div>;
}

const seconds = (ms: number | null) => ms === null ? '' : String(ms / 1000);
const toMs = (text: string) => text.trim() === '' ? null : Math.max(0, Math.round(Number(text) * 1000)) || 0;

export function Playback({ media, busy, onSave }: { media: MediaFile; busy: boolean; onSave: (defaults: VideoOptions | undefined) => void }) {
  const [o, setO] = useState<VideoOptions>({ ...defaultVideoOptions, ...media.defaults });
  const set = (patch: Partial<VideoOptions>) => setO(prev => ({ ...prev, ...patch }));
  return <form className="library-playback" onSubmit={e => { e.preventDefault(); onSave(o); }}>
    <p className="field-hint">{t("Used when this file is added to a service. Each service can still change them.")}</p>
    <div className="seam-row"><label>{t("Start (s)")}<input inputMode="decimal" value={seconds(o.start_ms)} onChange={e => set({ start_ms: toMs(e.target.value) ?? 0 })}/></label><label>{t("End (s)")}<input inputMode="decimal" placeholder={t("End of file")} value={seconds(o.end_ms)} onChange={e => set({ end_ms: toMs(e.target.value) })}/></label></div>
    <label className="setting-check"><input type="checkbox" checked={o.looping} onChange={e => set({ looping: e.target.checked })}/>{t("Loop")}</label>
    {media.kind === 'video' && <label className="setting-check"><input type="checkbox" checked={o.confidence} onChange={e => set({ confidence: e.target.checked })}/>{t("Show on the confidence screen")}</label>}
    <label>{t("Volume {volume}%", { volume: o.volume })}<input type="range" min={0} max={100} value={o.volume} onChange={e => set({ volume: Number(e.target.value) })}/></label>
    <label>{t("Speed")}<select value={o.rate_percent} onChange={e => set({ rate_percent: Number(e.target.value) })}>{[50, 75, 100, 125, 150, 200].map(r => <option key={r} value={r}>{r / 100}×</option>)}</select></label>
    <div className="seam-row"><button type="submit" className="primary-action" disabled={busy}>{t("Save defaults")}</button><button type="button" disabled={busy || !media.defaults} onClick={() => { setO(defaultVideoOptions); onSave(undefined); }}>{t("Reset")}</button></div>
  </form>;
}

export function Info({ media, missing, busy, onRename }: { media: MediaFile; missing: boolean; busy: boolean; onRename: (title: string) => void }) {
  const [title, setTitle] = useState(media.title);
  const changed = title.trim() && title.trim() !== media.title;
  return <div className="library-info">
    <form className="library-rename" onSubmit={e => { e.preventDefault(); if (changed) onRename(title.trim()); }}>
      <label>{t("Title")}<input aria-label={t("Title")} value={title} onChange={e => setTitle(e.target.value)}/></label>
      {changed && <button className="primary-action" disabled={busy}>{t("Rename")}</button>}
    </form>
    <dl className="library-facts">
      <div><dt>{t("Type")}</dt><dd>{kindName[media.kind]}</dd></div>
      <div><dt>{t("File")}</dt><dd className="library-path">{media.path ? fileName(media.path) : t("Not on this computer")}</dd></div>
      {missing && <div><dt>{t("Status")}</dt><dd>{t("Missing")}</dd></div>}
    </dl>
  </div>;
}
