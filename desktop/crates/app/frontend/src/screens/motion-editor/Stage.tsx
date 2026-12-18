import { useRef } from 'react';
import type { Layer } from '../../api/motion';
import { getAt, localTime, isKeyed, layerBox, sample, withTransform } from './model';
import { setKeyAt } from './keyframes';
import { usePreview } from './usePreview';
import type { Editor } from './useEditor';
import { isTauri } from '../../api/tauri';
import PreviewText from './PreviewText';
import { t } from '../../i18n';

export default function Stage({ ed }: { ed: Editor }) {
  const { template, region, time } = ed;
  const url = usePreview(template, region, localTime(template, region, time), ed.fields);
  const box = useRef<HTMLDivElement>(null);
  const drag = useRef<{ x: number; y: number; start: [number, number]; base: typeof template; layer: Layer } | null>(null);
  const scale = () => (box.current ? box.current.clientWidth / template.width : 1);

  function down(e: React.PointerEvent, layer: Layer) {
    e.stopPropagation();
    ed.setSelection({ layerId: layer.id, propPath: 'transform.position', keyframeIndex: null });
    const pos = sample(getAt(withTransform(layer, template), 'transform.position'), time) as [number, number];
    drag.current = { x: e.clientX, y: e.clientY, start: pos, base: template, layer };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    ed.begin();
  }

  function move(e: React.PointerEvent) {
    const d = drag.current;
    if (!d) return;
    const s = scale();
    const next: [number, number] = [d.start[0] + (e.clientX - d.x) / s, d.start[1] + (e.clientY - d.y) / s];
    const tol = 0.5 / template.fps;
    const cur = getAt(withTransform(d.layer, d.base), 'transform.position');
    ed.set(isKeyed(cur) ? setKeyAt(d.base, d.layer.id, 'transform.position', time, next, tol) : staticPosition(d.base, d.layer.id, next), false);
  }

  const layers = template.layers ?? [];
  return (
    <div className="me-stage">
      <div className="me-stage-view" onPointerDown={() => ed.setSelection({ layerId: null, propPath: null, keyframeIndex: null })}>
        <div className="me-canvas" ref={box} style={{ aspectRatio: `${template.width} / ${template.height}`, ['--ar' as string]: template.width / template.height }}>
          {url && <img src={url} alt="" draggable={false}/>}
          {!url && <div className="me-canvas-empty">{isTauri() ? t("Rendering preview…") : t("Preview renders in the desktop app")}<small className="meta-list"><span>{template.width} × {template.height}</span><span>{t("{fps} fps", { fps: template.fps })}</span></small></div>}
          {layers.filter(l => !l.hidden && time >= l.inPoint && time <= l.outPoint).map(l => {
            const b = layerBox(template, l, time);
            const p = (n: number) => `${(n / template.width) * 100}%`;
            return (
              <div key={l.id} className={`me-box${ed.selection.layerId === l.id ? ' selected' : ''}`}
                style={{ left: p(b.x), top: `${(b.y / template.height) * 100}%`, width: p(b.w), height: `${(b.h / template.height) * 100}%` }}
                onPointerDown={e => down(e, l)} onPointerMove={move} onPointerUp={() => { drag.current = null; }}/>
            );
          })}
        </div>
      </div>
      <PreviewText ed={ed}/>
    </div>
  );
}

function staticPosition(t: Editor['template'], id: string, pos: [number, number]) {
  return { ...t, layers: (t.layers ?? []).map(l => (l.id === id ? { ...withTransform(l, t), transform: { ...withTransform(l, t).transform!, position: pos } } : l)) };
}
