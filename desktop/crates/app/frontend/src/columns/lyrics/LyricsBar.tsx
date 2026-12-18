import { Icon } from '../../ui/Icons';
import type { LyricsView } from './useLyricsView';
import { t } from '../../i18n';

const COLUMNS = [2, 3, 4, 5, 6];

export default function LyricsBar({ view, onView }: { view: LyricsView; onView: (change: Partial<LyricsView>) => void }) {
  return <header className="lyrics-bar">
    <h2>{t("Slides")}</h2>
    {view.mode === 'grid' && <label className="lyrics-columns">
      <span>{t("Per row")}</span>
      <select value={view.columns} onChange={event => onView({ columns: Number(event.target.value) })}>
        {COLUMNS.map(n => <option key={n} value={n}>{n}</option>)}
      </select>
    </label>}
    <div className="lyrics-modes" role="group" aria-label={t("Slide view")}>
      <button aria-pressed={view.mode === 'stream'} title={t("One continuous list of lines")} onClick={() => onView({ mode: 'stream' })}><Icon name="stream"/><span>{t("Stream")}</span></button>
      <button aria-pressed={view.mode === 'grid'} title={t("Slides as tiles")} onClick={() => onView({ mode: 'grid' })}><Icon name="grid"/><span>{t("Grid")}</span></button>
    </div>
  </header>;
}
