import { useState } from 'react';
import { Icon } from '../../../ui/Icons';
import { mediaSource } from '../../../library/media';
import { defaultVideoOptions, type MediaFile, type VideoOptions } from '../../../api/models';
import { MediaThumb } from '../../../library/Thumbs';
import { isVideoPath } from '../../../output/preview';
import { useVideoPoster } from '../../../library/useVideoPoster';
import { fileName } from '../../../library/search';
import { kindName } from '../entries';
import { clock, useMediaInfo, type MediaJob } from '../mediaJob';
import TrimPreview from './TrimPreview';
import ImageCrop, { type CropBox } from './ImageCrop';
import { LighterCopy, RotateButtons, TechnicalFacts } from './MediaFacts';

export function Player({ media, missing }: { media: MediaFile; missing: boolean }) {
  const path = media.path ?? '';
  const poster = useVideoPoster(media.kind === 'video' ? path : '');
  if (missing) return <p className="empty-panel">This file is missing. Use “Find them in a folder…” under Missing files.</p>;
  if (media.kind === 'audio') return <div className="library-audio"><Icon name="audio"/><audio controls src={mediaSource(path)} preload="none"/></div>;
  if (media.kind === 'video' || isVideoPath(path)) return <video className="library-player" controls muted src={mediaSource(path)} poster={poster || undefined} preload="metadata"/>;
  return <div className="library-player"><MediaThumb kind="image" path={path}/></div>;
}

const seconds = (ms: number | null) => ms === null ? '' : String(ms / 1000);
const toMs = (text: string) => text.trim() === '' ? null : Math.max(0, Math.round(Number(text) * 1000)) || 0;

type PlaybackProps = { media: MediaFile; busy: boolean; job: MediaJob; missing: boolean; onSave: (defaults: VideoOptions | undefined) => void };

export function Playback({ media, busy, job, missing, onSave }: PlaybackProps) {
  const [o, setO] = useState<VideoOptions>({ ...defaultVideoOptions, ...media.defaults });
  const set = (patch: Partial<VideoOptions>) => setO(prev => ({ ...prev, ...patch }));
  const info = useMediaInfo(media.id, !missing);
  const end = o.end_ms ?? info?.durationMs ?? null;
  const trimmed = end !== null && end > o.start_ms && (o.start_ms > 0 || o.end_ms !== null);
  return <form className="library-playback" onSubmit={e => { e.preventDefault(); onSave(o); }}>
    <p className="field-hint">Used when this file is added to a service. Each service can still change them.</p>
    {!missing && <TrimPreview media={media} onStart={start_ms => set({ start_ms })} onEnd={end_ms => set({ end_ms })}/>}
    <div className="seam-row"><label>Start (s)<input inputMode="decimal" value={seconds(o.start_ms)} onChange={e => set({ start_ms: toMs(e.target.value) ?? 0 })}/></label><label>End (s)<input inputMode="decimal" placeholder="End of file" value={seconds(o.end_ms)} onChange={e => set({ end_ms: toMs(e.target.value) })}/></label></div>
    <label className="setting-check"><input type="checkbox" checked={o.looping} onChange={e => set({ looping: e.target.checked })}/>Loop</label>
    {media.kind === 'video' && <label className="setting-check"><input type="checkbox" checked={o.confidence} onChange={e => set({ confidence: e.target.checked })}/>Show on the confidence screen</label>}
    <label>Volume {o.volume}%<input type="range" min={0} max={100} value={o.volume} onChange={e => set({ volume: Number(e.target.value) })}/></label>
    <label>Speed<select value={o.rate_percent} onChange={e => set({ rate_percent: Number(e.target.value) })}>{[50, 75, 100, 125, 150, 200].map(r => <option key={r} value={r}>{r / 100}×</option>)}</select></label>
    <div className="seam-row"><button type="submit" className="primary-action" disabled={busy}>Save defaults</button><button type="button" disabled={busy || !media.defaults} onClick={() => { setO(defaultVideoOptions); onSave(undefined); }}>Reset</button></div>
    {trimmed && end !== null && <button type="button" disabled={busy || missing || !!job.status?.running} onClick={() => void job.start(media.id, { startMs: o.start_ms, endMs: end })}>Save {clock(o.start_ms)} to {clock(end)} as a new file</button>}
  </form>;
}

type InfoProps = { media: MediaFile; missing: boolean; busy: boolean; job: MediaJob; onRename: (title: string) => void; onRotate: (quarterTurns: number) => void; onCrop: (box: CropBox) => void };

export function Info({ media, missing, busy, job, onRename, onRotate, onCrop }: InfoProps) {
  const [title, setTitle] = useState(media.title);
  const [cropping, setCropping] = useState(false);
  const info = useMediaInfo(media.id, !missing);
  const working = busy || !!job.status?.running;
  const changed = title.trim() && title.trim() !== media.title;
  return <div className="library-info">
    <form className="library-rename" onSubmit={e => { e.preventDefault(); if (changed) onRename(title.trim()); }}>
      <label>Title<input aria-label="Title" value={title} onChange={e => setTitle(e.target.value)}/></label>
      {changed && <button className="primary-action" disabled={busy}>Rename</button>}
    </form>
    <dl className="library-facts">
      <div><dt>Type</dt><dd>{kindName[media.kind]}</dd></div>
      <div><dt>File</dt><dd className="library-path">{media.path ? fileName(media.path) : 'Not on this computer'}</dd></div>
      {info && <TechnicalFacts info={info}/>}
      {missing && <div><dt>Status</dt><dd>Missing</dd></div>}
    </dl>
    {info && media.kind === 'video' && <LighterCopy info={info} busy={working} onMake={() => void job.start(media.id)} onExtractAudio={() => void job.extractAudio(media.id)}/>}
    {media.kind === 'image' && !missing && (cropping && media.path
      ? <ImageCrop path={media.path} busy={working} onSave={box => { setCropping(false); onCrop(box); }} onCancel={() => setCropping(false)}/>
      : <RotateButtons busy={working} onTurn={onRotate} onCrop={() => setCropping(true)}/>)}
  </div>;
}
