import type { ProjectionSplit } from './useProjectionSplit';
import { t } from '../../i18n';

export default function SplitDivider({ split }: { split: ProjectionSplit }) {
  return <div className="split-divider" role="separator" aria-label={t("Resize the projection preview")}
    aria-orientation="horizontal" aria-valuenow={Math.round(split.height ?? 0)} aria-valuemin={split.min} aria-valuemax={Math.round(split.most)} tabIndex={0}
    title={t("Drag to share the space between projection and confidence. Double-click to fit the projection preview.")}
    onDoubleClick={split.reset}
    onPointerDown={event => {
      event.preventDefault();
      event.currentTarget.setPointerCapture(event.pointerId);
      split.start(event.clientY);
    }}
    onPointerMove={event => split.move(event.clientY)}
    onPointerUp={split.finish} onLostPointerCapture={split.finish} onPointerCancel={split.finish}
    onKeyDown={event => {
      if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return;
      event.preventDefault();
      split.nudge(event.key === 'ArrowDown' ? 16 : -16);
    }}/>;
}
