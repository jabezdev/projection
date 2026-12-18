import type { BlendMode, Layer, MatteMode } from '../../api/motion';
import { Glyph } from './glyphs';
import { t } from '../../i18n';

const BLENDS: BlendMode[] = ['normal', 'add', 'screen', 'multiply', 'overlay'];
const MATTES: MatteMode[] = ['alpha', 'alphaInverted', 'luma', 'lumaInverted'];

type Props = { layer: Layer; layers: Layer[]; below?: string; patch: (fn: (l: Layer) => Layer) => void; onRemove: () => void };

export default function LayerMenu({ layer: l, layers, below, patch, onRemove }: Props) {
  return (
    <div className="me-layer-menu" onClick={e => e.stopPropagation()}>
      <label>{t("Parent")}<select value={l.parent ?? ''} onChange={e => patch(x => ({ ...x, parent: e.target.value || undefined }))}>
        <option value="">{t("None")}</option>
        {layers.filter(o => o.id !== l.id).map(o => <option key={o.id} value={o.id}>{o.name}</option>)}
      </select></label>
      <label>{t("Blend")}<select value={l.blend ?? 'normal'} onChange={e => patch(x => ({ ...x, blend: e.target.value as BlendMode }))}>
        {BLENDS.map(b => <option key={b}>{b}</option>)}
      </select></label>
      <label>{t("Matte")}<select value={l.matte ? `${l.matte.mode}` : ''} onChange={e => patch(x => ({ ...x, matte: e.target.value ? { layer: below ?? '', mode: e.target.value as MatteMode } : undefined }))}>
        <option value="">{t("None")}</option>
        {MATTES.map(m => <option key={m}>{m}</option>)}
      </select></label>
      <button className="me-layer-delete" onClick={onRemove}><Glyph name="trash"/>{t("Delete layer")}</button>
    </div>
  );
}
