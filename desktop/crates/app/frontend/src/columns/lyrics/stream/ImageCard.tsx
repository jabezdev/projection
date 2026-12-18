import { useEffect, useState } from 'react';
import { defaultVideoOptions, type MediaFit } from '../../../api/models';
import { Background } from '../../../song/SlidePreview';
import { useOutputConfig } from '../../../output/preview';
import ItemBar from './ItemBar';
import Switch from './Switch';
import { withOptions } from './edit';
import type { CardProps } from './types';
import { t, N_ } from '../../../i18n';

const FITS = [N_("Fit"), N_("Fill"), N_("Stretch")] as const;
const HOLDS = [0, 5, 10, 20, 30, 60];
const toFit = (label: string) => label.toLowerCase() as MediaFit;

function useSecondsLeft(at?: number) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!at) return;
    const timer = window.setInterval(() => setNow(Date.now()), 250);
    return () => window.clearInterval(timer);
  }, [at]);
  return at ? Math.max(0, Math.ceil((at - now) / 1000)) : null;
}

export default function ImageCard({ item, marks, advanceAt, onCue, onEdit }: CardProps) {
  const config = useOutputConfig();
  const left = useSecondsLeft(marks.live !== null ? advanceAt : undefined);
  if (item.kind.kind !== 'image') return null;
  const options = { ...defaultVideoOptions, ...item.kind.data.options };
  const fit = options.fit ?? (config.backgroundFit === 'cover' ? 'fill' : 'fit');
  const label = FITS.find(f => toFit(f) === fit) ?? N_("Fit");
  const hold = Math.round((options.advance_ms ?? 0) / 1000);
  return <>
    <ItemBar item={item} marks={marks}>{left !== null && <span className="bar-note">{t("Next item in {left} s", { left })}</span>}</ItemBar>
    <div className="image-card">
      <button className={`media-thumb ${marks.live !== null ? 'is-live' : ''}`} aria-label={t("Put {title} on air", { title: item.title || t("image") })} onClick={() => onCue()} data-step-index={0}>
        <Background path={item.kind.data.path} fit={fit === 'fill' ? 'cover' : 'contain'}/>
      </button>
      <div className="card-options">
        <label className="opt-row"><span>{t("Picture")}</span><Switch label={t("Picture fit")} options={FITS} value={label} onChange={f => onEdit(s => withOptions(s, { fit: toFit(f) }))}/></label>
        <label className="opt-row opt-check"><input type="checkbox" checked={options.confidence} onChange={e => onEdit(s => withOptions(s, { confidence: e.target.checked }))}/><span>{t("Also on confidence")}</span></label>
        <label className="opt-row"><span>{t("Then")}</span>
          <select value={hold} onChange={e => onEdit(s => withOptions(s, { advance_ms: Number(e.target.value) ? Number(e.target.value) * 1000 : undefined }))}>
            {HOLDS.map(s => <option key={s} value={s}>{s ? t("Next item after {s} s", { s }) : t("Stay up")}</option>)}
          </select>
        </label>
      </div>
    </div>
  </>;
}
