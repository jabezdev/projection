import type { ReactNode } from 'react';
import type { Passage, PassageSlide, VersePlace, VerseStep } from '../../api/models';
import { SlidePreview } from '../../song/SlidePreview';
import type { OutputConfig } from '../../output/outputState';
import { Icon } from '../../ui/Icons';
import { samePlace } from './picks';

type Props = {
  passage: Passage | null; reference: string; config: OutputConfig; background: string; onAir: VersePlace | null;
  size: number; onSize: (size: number) => void; follow: boolean; onFollow: (follow: boolean) => void; following: boolean;
  favourite: boolean; onToggleFavourite: () => void;
  onStep: (action: VerseStep) => void;
  onSlide: (slide: PassageSlide, show: boolean) => void; children: ReactNode;
};

export default function SlidesPanel({ passage, reference, config, background, onAir, size, onSize, follow, onFollow, following, favourite, onToggleFavourite, onStep, onSlide, children }: Props) {
  const slides = reference ? passage?.slides ?? [] : [];
  return <section className="bible-slides" aria-label="Slides">
    <header>
      <strong>{reference ? passage?.title ?? reference : 'Nothing picked yet'}</strong>
      {reference && <button type="button" className={`icon-button bible-star ${favourite ? 'is-active' : ''}`} aria-pressed={favourite}
        aria-label={favourite ? 'Remove from favourites' : 'Save to favourites'} title={favourite ? 'Remove from favourites' : 'Save to favourites'} onClick={onToggleFavourite}>
        <Icon name="star"/>
      </button>}
      <label className="bible-size" title="Preview size">Size<input type="range" aria-label="Preview size" min={140} max={640} step={10} value={size} onChange={e => onSize(Number(e.target.value))}/></label>
    </header>
    <div className="bible-slides-bar">
      <label className="setting-check" title="While this passage is on air, picking verses or clicking a slide changes the screen right away">
        <input type="checkbox" checked={follow} onChange={e => onFollow(e.target.checked)}/>Screen follows the picks
      </label>
      <div className="bible-step-strip" role="group" aria-label="Step verses">
        <button type="button" disabled={!reference} title="Previous verse (Ctrl+Left)" onClick={() => onStep('prev_verse')}><Icon name="left"/>Prev</button>
        <button type="button" disabled={!reference} title="Append next verse (Ctrl+Shift+Right)" onClick={() => onStep('append_next')}>+ Verse</button>
        <button type="button" disabled={!reference} title="Next verse (Ctrl+Right)" onClick={() => onStep('next_verse')}>Next<Icon name="right"/></button>
      </div>
      <small>{following ? 'On air' : `${slides.length} slide${slides.length === 1 ? '' : 's'}`}</small>
    </div>
    {passage?.warning && reference && <p className="passage-warning" role="status">{passage.warning}</p>}
    <div className="bible-slide-grid" style={{ gridTemplateColumns: `repeat(auto-fill, minmax(${size}px, 1fr))` }}>
      {slides.map(slide => <button key={`${slide.book}:${slide.chapter}:${slide.verse}`} type="button" className="bible-slide" data-live={samePlace(slide, onAir) || undefined}
        title={following ? 'Click to show this verse' : 'Double-click to show this verse'} onClick={() => onSlide(slide, false)} onDoubleClick={() => onSlide(slide, true)}>
        <SlidePreview text={slide.text} parallel={slide.parallel || undefined} caption={slide.caption} verse={slide.verse} redLetter={slide.redLetter} parallelRedLetter={slide.parallelRedLetter} background={background} config={config}/>
        <span className="bible-slide-caption">{slide.caption.split(' (')[0]}</span>
      </button>)}
      {!slides.length && <p className="field-hint">{reference ? 'Loading the verses…' : 'Drag across verse numbers on the left, or type a reference or a few words.'}</p>}
    </div>
    <footer>{children}</footer>
  </section>;
}
