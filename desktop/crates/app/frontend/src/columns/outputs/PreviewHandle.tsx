import type { PreviewResize } from './useConfidenceHeight';
import { t } from '../../i18n';

export default function PreviewHandle({ resize }: { resize: PreviewResize }) {
  return <div className="preview-handle" role="separator" aria-label={t("Resize the confidence preview")} aria-orientation="horizontal" tabIndex={0}
    title={t("Drag to resize the confidence preview. Double-click to fill the space again.")}
    onDoubleClick={resize.fill}
    onPointerDown={event => { event.preventDefault(); event.currentTarget.setPointerCapture(event.pointerId); resize.start(event.clientY); }}
    onPointerMove={event => resize.move(event.clientY)}
    onPointerUp={resize.finish} onLostPointerCapture={resize.finish} onPointerCancel={resize.finish}
    onKeyDown={event => {
      if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return;
      event.preventDefault();
      resize.nudge(event.key === 'ArrowDown' ? 16 : -16);
    }}/>;
}
