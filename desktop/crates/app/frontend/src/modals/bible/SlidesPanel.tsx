import type { ReactNode } from 'react';
import type { Passage, PassageSlide, VersePlace } from '../../api/models';
import { SlidePreview } from '../../song/SlidePreview';
import type { OutputConfig } from '../../output/outputState';
import { samePlace } from './picks';
import { t, tp } from '../../i18n';

type Props = {
  passage: Passage | null; reference: string; config: OutputConfig; background: string; onAir: VersePlace | null;
  size: number; onSize: (size: number) => void; follow: boolean; onFollow: (follow: boolean) => void; following: boolean;
  onSlide: (slide: PassageSlide, show: boolean) => void; children: ReactNode;
};

export default function SlidesPanel({ passage, reference, config, background, onAir, size, onSize, follow, onFollow, following, onSlide, children }: Props) {
  const slides = reference ? passage?.slides ?? [] : [];
  return <section className="bible-slides" aria-label={t("Slides")}>
    <header>
      <strong>{reference ? passage?.title ?? reference : t("Nothing picked yet")}</strong>
      <label className="bible-size" title={t("Preview size")}>{t("Size")}<input type="range" aria-label={t("Preview size")} min={140} max={640} step={10} value={size} onChange={e => onSize(Number(e.target.value))}/></label>
    </header>
    <div className="bible-slides-bar">
      <label className="setting-check" title={t("While this passage is on air, picking verses or clicking a slide changes the screen right away")}>
        <input type="checkbox" checked={follow} onChange={e => onFollow(e.target.checked)}/>{t("Screen follows the picks")}
      </label>
      <small>{following ? t("On air") : tp(slides.length, "{n} slide", "{n} slides")}</small>
    </div>
    {passage?.warning && reference && <p className="passage-warning" role="status">{passage.warning}</p>}
    <div className="bible-slide-grid" style={{ gridTemplateColumns: `repeat(auto-fill, minmax(${size}px, 1fr))` }}>
      {slides.map(slide => <button key={`${slide.book}:${slide.chapter}:${slide.verse}`} type="button" className="bible-slide" data-live={samePlace(slide, onAir) || undefined}
        title={following ? t("Click to show this verse") : t("Double-click to show this verse")} onClick={() => onSlide(slide, false)} onDoubleClick={() => onSlide(slide, true)}>
        <SlidePreview text={slide.text} parallel={slide.parallel || undefined} background={background} config={config}/>
        <span className="bible-slide-caption">{slide.caption.split(' (')[0]}</span>
      </button>)}
      {!slides.length && <p className="field-hint">{reference ? t("Loading the verses…") : t("Drag across verse numbers on the left, or type a reference or a few words.")}</p>}
    </div>
    <footer>{children}</footer>
  </section>;
}
