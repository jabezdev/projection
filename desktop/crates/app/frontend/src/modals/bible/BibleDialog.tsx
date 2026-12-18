import { useEffect, useEffectEvent, useRef, useState, type KeyboardEvent } from 'react';
import type { LiveService, MediaFile, PassageSlide, ServiceItem } from '../../api/models';
import { readLayout, readPreference, useBibles, useBibleSearch, useOutline, usePassage, writeLayout, writePreference, type BibleLayout, type BiblePreference } from '../../api/bible';
import { backgroundPath } from '../../api/resolve';
import { scriptureItem } from '../../service/serviceItems';
import type { OutputConfig } from '../../output/outputState';
import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';
import { placeLabel, referenceOf, usePicks } from './picks';
import { useOnAir } from './useOnAir';
import { useSplit } from './useSplit';
import SearchBar from './SearchBar';
import PassageGrid from './PassageGrid';
import SlidesPanel from './SlidesPanel';
import LookTiles from './LookTiles';
import { scriptureConfig } from '../../output/looks';
import { t } from '../../i18n';

export type Where = 'live' | 'end';
type Props = {
  live: LiveService | null; activeItemId: string | null; activeStep: number | null; media: MediaFile[]; config: OutputConfig;
  onInsert: (item: ServiceItem, where: Where) => Promise<void>; onSave: (item: ServiceItem, original: ServiceItem) => Promise<void>;
  onCue: (itemId: string, index: number) => Promise<void>; onEditLooks: () => void; onClose: () => void;
};

export default function BibleDialog({ live, activeItemId, activeStep, media, config, onInsert, onSave, onCue, onEditLooks, onClose }: Props) {
  const bibles = useBibles();
  const [pref, setPref] = useState(readPreference);
  const [layout, setLayout] = useState(readLayout);
  const [query, setQuery] = useState('');
  const [status, setStatus] = useState('');
  const picks = usePicks();
  const outline = useOutline(pref.translation);
  const split = useSplit(layout.slidesWidth, slidesWidth => changeLayout({ slidesWidth }));
  const onAir = useOnAir({ live, activeItemId, activeStep, onCue });
  const words = !!query.trim() && !/\d/.test(query);
  const typed = usePassage(words ? '' : query, pref.translation, '');
  const hits = useBibleSearch(words ? query : '', pref.translation);
  const reference = referenceOf(picks.picks, outline);
  const loaded = usePassage(reference, pref.translation, pref.parallel);
  const lastPassage = useRef(loaded);
  if (loaded) lastPassage.current = loaded;
  const passage = loaded ?? lastPassage.current;
  const lookConfig = scriptureConfig(config, pref.look);
  const background = pref.background ? backgroundPath(pref.background, media) : '';
  const label = (slide = picks.last ?? picks.picks[0]) => slide ? placeLabel(slide, outline) : '';
  const onAirPlace = passage?.slides.find(s => onAir.onAirLabel && s.caption.split(' (')[0] === onAir.onAirLabel) ?? null;

  function changeLayout(patch: Partial<BibleLayout>) { setLayout(l => { const next = { ...l, ...patch }; writeLayout(next); return next; }); }
  function choose(patch: Partial<BiblePreference>) { setPref(p => ({ ...p, ...patch })); writePreference(patch); }
  const build = () => scriptureItem(reference, pref.translation, pref.parallel || undefined, pref.look, pref.background);

  const pickTyped = useEffectEvent((slides: PassageSlide[]) => picks.choose(slides.map(({ book, chapter, verse }) => ({ book, chapter, verse }))));
  useEffect(() => { if (typed?.slides.length) pickTyped(typed.slides); }, [typed]);

  const followOnAir = useEffectEvent(() => {
    const saved = onAir.saved;
    if (!onAir.following || !layout.follow || picks.painting || !reference || saved?.content.kind !== 'scripture') return;
    const c = saved.content;
    if (c.reference === reference && c.translation === pref.translation && (c.parallel ?? '') === pref.parallel && c.look === pref.look && saved.background === pref.background) return;
    const next: ServiceItem = { ...saved, background: pref.background, content: { ...c, reference, translation: pref.translation, parallel: pref.parallel || undefined, look: pref.look } };
    onAir.cueAfterSave(reference, c.reference === reference && onAir.onAirLabel ? onAir.onAirLabel : label());
    void onSave(next, saved).catch(e => setStatus(String(e)));
  });
  useEffect(() => followOnAir(), [reference, pref, picks.painting, onAir.following, layout.follow]);

  async function show(target?: PassageSlide) {
    if (!reference) return;
    const at = target ? placeLabel(target, outline) : label(picks.picks[0]);
    if (onAir.following) { onAir.cueNow(at); return; }
    const item = build();
    onAir.start(item.id, reference, at);
    try { await onInsert(item, 'live'); setStatus(''); } catch (e) { setStatus(String(e)); }
  }

  async function add(where: Where) {
    try { await onInsert(build(), where); setStatus((where === 'end' ? t("Added {reference} to the end.", { reference }) : t("Added {reference} after the item on air.", { reference }))); } catch (e) { setStatus(String(e)); }
  }

  function keys(e: KeyboardEvent<HTMLElement>) {
    const target = e.target as HTMLElement;
    if (e.key !== 'Enter' || target.closest('button, select, textarea, [role="dialog"] [role="dialog"]') || (target instanceof HTMLInputElement && target.type !== 'text' && target.type !== 'search')) return;
    e.preventDefault();
    if (reference) void show();
    else if (hits?.length) picks.choose([hits[0]]);
  }

  const none = !reference || !live;
  return <Modal onDismiss={onClose}>
    <section className="compact-modal bible-dialog" role="dialog" aria-modal="true" aria-label={t("Bible")} onKeyDown={keys}>
      <header className="bible-dialog-head"><Icon name="bible"/><h2>{t("Bible")}</h2><button type="button" className="icon-button" aria-label={t("Close")} onClick={onClose}><Icon name="close"/></button></header>
      <div className="bible-dialog-body" ref={split.box} style={{ gridTemplateColumns: `minmax(0, 1fr) 9px ${split.column}` }}>
        <div className="bible-finder">
          <SearchBar query={query} onQuery={setQuery} onClear={() => { setQuery(''); picks.clear(); }} bibles={bibles} translation={pref.translation} parallel={pref.parallel}
            onVersion={(translation, parallel) => choose({ translation, parallel })} hits={hits} words={words} onHit={(hit, more) => more ? picks.add(hit) : picks.choose([hit])}/>
          <PassageGrid outline={outline} picks={picks} hits={words ? hits ?? [] : []} liveVerse={onAirPlace && onAirPlace.book === picks.view.book && onAirPlace.chapter === picks.view.chapter ? onAirPlace.verse : null}/>
        </div>
        <div className="bible-split" role="separator" aria-orientation="vertical" aria-label={t("Resize the slides")} tabIndex={0} onPointerDown={split.start} onKeyDown={split.keys}/>
        <SlidesPanel passage={passage} reference={reference} config={lookConfig} background={background} onAir={onAirPlace} size={layout.previewSize} onSize={previewSize => changeLayout({ previewSize })}
          follow={layout.follow} onFollow={follow => changeLayout({ follow })} following={onAir.following}
          onSlide={(slide, double) => { if (double || (onAir.following && layout.follow)) void show(slide); }}>
          <LookTiles config={config} sample={passage?.slides[0]?.text ?? 'For God so loved the world'} media={media} look={pref.look} onLook={look => choose({ look })} onEditLooks={onEditLooks}
            background={pref.background} onBackground={bg => choose({ background: bg })}/>
          <div className="bible-actions">
            <button type="button" className="primary-action bible-show" disabled={none} onClick={() => void show()}>{t("Show now")}</button>
            <div className="bible-add">
              <button type="button" disabled={none} onClick={() => void add('end')}>{t("Add to the end")}</button>
              <button type="button" disabled={none} onClick={() => void add('live')}>{t("Add after the item on air")}</button>
            </div>
          </div>
          {(status || !live) && <p className="field-hint bible-status" role="status">{live ? status : t("Load a service first.")}</p>}
        </SlidesPanel>
      </div>
    </section>
  </Modal>;
}
