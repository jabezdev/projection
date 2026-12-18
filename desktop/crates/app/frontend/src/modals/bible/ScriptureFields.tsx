import type { BibleInfo, Passage } from '../../api/models';
import { t, tp } from '../../i18n';

export function TranslationPicker({ bibles, translation, parallel, onTranslation, onParallel }: {
  bibles: BibleInfo[]; translation: string; parallel: string; onTranslation: (id: string) => void; onParallel: (id: string) => void;
}) {
  const known = (id: string) => !id || bibles.some(b => b.id === id);
  return <div className="scripture-translations">
    <label>{t("Translation")}<select aria-label={t("Translation")} value={translation} onChange={e => onTranslation(e.target.value)}>
      {!known(translation) && <option value={translation}>{t("{v} (not on this computer)", { v: translation.toUpperCase() })}</option>}
      {bibles.map(b => <option key={b.id} value={b.id}>{b.abbreviation} ({b.name})</option>)}
    </select></label>
    <label>{t("Side by side")}<select aria-label={t("Second translation")} value={parallel} onChange={e => onParallel(e.target.value)}>
      <option value="">{t("None")}</option>
      {!known(parallel) && <option value={parallel}>{t("{v} (not on this computer)", { v: parallel.toUpperCase() })}</option>}
      {bibles.filter(b => b.id !== translation).map(b => <option key={b.id} value={b.id}>{b.abbreviation} ({b.name})</option>)}
    </select></label>
  </div>;
}

export function PassagePreview({ passage, empty }: { passage: Passage | null; empty: string }) {
  if (!passage) return <p className="field-hint">{empty}</p>;
  return <div className="passage-preview">
    {passage.warning && <p className="passage-warning" role="status">{passage.warning}</p>}
    {passage.slides.length > 0 && <p className="passage-title">{passage.title}<small>{tp(passage.slides.length, "{n} slide", "{n} slides")}</small></p>}
    <ol className="passage-verses">{passage.slides.map((slide, index) => <li key={index}>
      <small>{slide.caption.split(' (')[0]}</small>
      <span>{slide.text}</span>
      {slide.parallel && <span className="passage-parallel">{slide.parallel}</span>}
    </li>)}</ol>
  </div>;
}
