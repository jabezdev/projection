import { MIN_COLUMN } from './columnWidths';
import type { ColumnDividers } from './useColumns';
import { t } from '../i18n';

export default function ColumnDivider({ index, columns }: { index: 0 | 1; columns: ColumnDividers }) {
  const [left, right] = columns.widths;
  return <div className="column-divider" role="separator"
    aria-label={index === 0 ? t("Resize session and lyrics columns") : t("Resize lyrics and controls columns")}
    aria-orientation="vertical" aria-valuenow={Math.round(index === 0 ? left : right)} aria-valuemin={MIN_COLUMN}
    aria-valuemax={Math.round(columns.available - (index === 0 ? right : left) - MIN_COLUMN)} tabIndex={0}
    onDoubleClick={columns.reset}
    onPointerDown={event => {
      event.preventDefault();
      event.currentTarget.setPointerCapture(event.pointerId);
      columns.start(index, event.clientX);
    }}
    onPointerMove={event => columns.move(index, event.clientX)}
    onPointerUp={columns.finish} onLostPointerCapture={columns.finish}
    onPointerCancel={columns.finish}
    onKeyDown={event => {
      if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
      event.preventDefault();
      columns.nudge(index, event.key === 'ArrowRight' ? 16 : -16);
    }}/>;
}
