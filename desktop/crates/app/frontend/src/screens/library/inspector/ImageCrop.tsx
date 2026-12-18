import { useState } from 'react';
import { useMediaUrl } from '../../../library/useMediaUrl';

export type CropBox = { x: number; y: number; width: number; height: number };
type Preset = '16:9' | '4:3' | '1:1' | 'free';

const RATIOS: Record<Exclude<Preset, 'free'>, number> = { '16:9': 16 / 9, '4:3': 4 / 3, '1:1': 1 };

function fitRatio(naturalW: number, naturalH: number, target: number): CropBox {
  const imageRatio = naturalW / Math.max(1, naturalH);
  if (imageRatio > target) {
    const width = target / imageRatio;
    return { x: (1 - width) / 2, y: 0, width, height: 1 };
  }
  const height = imageRatio / target;
  return { x: 0, y: (1 - height) / 2, width: 1, height };
}

type Props = { path: string; busy: boolean; onSave: (box: CropBox) => void; onCancel: () => void };

export default function ImageCrop({ path, busy, onSave, onCancel }: Props) {
  const url = useMediaUrl(path);
  const [natural, setNatural] = useState<{ w: number; h: number }>({ w: 16, h: 9 });
  const [preset, setPreset] = useState<Preset>('16:9');
  const [box, setBox] = useState<CropBox>({ x: 0, y: 0, width: 1, height: 1 });

  function pickPreset(next: Preset) {
    setPreset(next);
    if (next === 'free') return;
    setBox(fitRatio(natural.w, natural.h, RATIOS[next]));
  }

  function resize(scale: number) {
    if (preset === 'free') return;
    const base = fitRatio(natural.w, natural.h, RATIOS[preset]);
    const width = Math.max(0.1, base.width * scale);
    const height = Math.max(0.1, base.height * scale);
    const cx = box.x + box.width / 2;
    const cy = box.y + box.height / 2;
    setBox({ x: Math.min(1 - width, Math.max(0, cx - width / 2)), y: Math.min(1 - height, Math.max(0, cy - height / 2)), width, height });
  }

  const maxW = preset === 'free' ? 1 : fitRatio(natural.w, natural.h, RATIOS[preset]).width;
  const zoom = Math.min(1, Math.max(0.1, box.width / Math.max(0.01, maxW)));
  const setEdge = (patch: Partial<CropBox>) => setBox(prev => {
    const width = Math.min(1, Math.max(0.1, patch.width ?? prev.width));
    const height = Math.min(1, Math.max(0.1, patch.height ?? prev.height));
    const x = Math.min(1 - width, Math.max(0, patch.x ?? prev.x));
    const y = Math.min(1 - height, Math.max(0, patch.y ?? prev.y));
    return { x, y, width, height };
  });

  return <div className="library-crop">
    <div className="crop-stage">
      {url && <img src={url} alt="" onLoad={e => { const w = e.currentTarget.naturalWidth || 16; const h = e.currentTarget.naturalHeight || 9; setNatural({ w, h }); setBox(fitRatio(w, h, RATIOS['16:9'])); }}/>}
      <div className="crop-frame" style={{ left: `${box.x * 100}%`, top: `${box.y * 100}%`, width: `${box.width * 100}%`, height: `${box.height * 100}%` }}/>
    </div>
    <div className="seam-row">
      {(['16:9', '4:3', '1:1', 'free'] as const).map(p => <button key={p} type="button" aria-pressed={preset === p} onClick={() => pickPreset(p)}>{p === 'free' ? 'Free' : p}</button>)}
    </div>
    {preset !== 'free'
      ? <div className="crop-sliders">
        <label>Size ({Math.round(zoom * 100)}%)<input type="range" min={15} max={100} value={Math.round(zoom * 100)} onChange={e => resize(Number(e.target.value) / 100)}/></label>
        {box.width < 0.999 && <label>Left to right<input type="range" min={0} max={Math.round((1 - box.width) * 1000)} value={Math.round(box.x * 1000)} onChange={e => setEdge({ x: Number(e.target.value) / 1000 })}/></label>}
        {box.height < 0.999 && <label>Top to bottom<input type="range" min={0} max={Math.round((1 - box.height) * 1000)} value={Math.round(box.y * 1000)} onChange={e => setEdge({ y: Number(e.target.value) / 1000 })}/></label>}
      </div>
      : <div className="crop-sliders">
        <label>Left ({Math.round(box.x * 100)}%)<input type="range" min={0} max={Math.round((1 - box.width) * 100)} value={Math.round(box.x * 100)} onChange={e => setEdge({ x: Number(e.target.value) / 100 })}/></label>
        <label>Top ({Math.round(box.y * 100)}%)<input type="range" min={0} max={Math.round((1 - box.height) * 100)} value={Math.round(box.y * 100)} onChange={e => setEdge({ y: Number(e.target.value) / 100 })}/></label>
        <label>Width ({Math.round(box.width * 100)}%)<input type="range" min={10} max={100} value={Math.round(box.width * 100)} onChange={e => setEdge({ width: Number(e.target.value) / 100 })}/></label>
        <label>Height ({Math.round(box.height * 100)}%)<input type="range" min={10} max={100} value={Math.round(box.height * 100)} onChange={e => setEdge({ height: Number(e.target.value) / 100 })}/></label>
      </div>}
    <div className="seam-row">
      <button type="button" className="primary-action" disabled={busy} onClick={() => onSave(box)}>Save cropped copy</button>
      <button type="button" disabled={busy} onClick={onCancel}>Cancel</button>
    </div>
  </div>;
}
