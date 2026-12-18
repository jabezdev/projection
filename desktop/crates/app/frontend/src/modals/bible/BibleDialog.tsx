import { useEffect, useEffectEvent, useMemo, useRef, useState, type KeyboardEvent } from 'react';
import type { BibleBookmark, BibleHit, BibleSearchScope, LiveService, MediaFile, PassageSlide, ServiceItem, VerseStep } from '../../api/models';
import { readLayout, readPreference, sortBiblesByFavourite, stepBibleReference, useBibleBookmarks, useBibleLookup, useBibles, useFavouriteBibles, useOutline, usePassage, writeLayout, writePreference, type BibleLayout, type BiblePreference } from '../../api/bible';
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
import SavedPassages from './SavedPassages';
import SlidesPanel from './SlidesPanel';
import LookTiles from './LookTiles';
import { scriptureConfig } from '../../output/looks';

export type Where = 'live' | 'end';
type Props = {
  live: LiveService | null; activeItemId: string | null; activeStep: number | null; media: MediaFile[]; config: OutputConfig;
  onInsert: (item: ServiceItem, where: Where) => Promise<void>; onSave: (item: ServiceItem, original: ServiceItem) => Promise<void>;
  onCue: (itemId: string, index: number) => Promise<void>; onEditLooks: () => void; onClose: () => void;
};

export default function BibleDialog({ live, activeItemId, activeStep, media, config, onInsert, onSave, onCue, onEditLooks, onClose }: Props) {
  const rawBibles = useBibles();
  const favBibles = useFavouriteBibles();
  const bibles = useMemo(() => sortBiblesByFavourite(rawBibles, favBibles.ids), [rawBibles, favBibles.ids]);
  const bookmarks = useBibleBookmarks();
  const [tab, setTab] = useState<'browse' | 'recent' | 'favourites'>('browse');
  const [pref, setPref] = useState(readPreference);
  const [layout, setLayout] = useState(readLayout);
  const [query, setQuery] = useState('');
  const [scope, setScope] = useState<BibleSearchScope>({ kind: 'all' });
  const [allTranslations, setAllTranslations] = useState(false);
  const [status, setStatus] = useState('');
  const picks = usePicks();
  const outline = useOutline(pref.translation);
  const split = useSplit(layout.slidesWidth, slidesWidth => changeLayout({ slidesWidth }));
  const onAir = useOnAir({ live, activeItemId, activeStep, onCue });
  const activeScope = useMemo<BibleSearchScope>(() => scope.kind === 'book' ? { kind: 'book', book: picks.view.book } : scope, [scope, picks.view.book]);
  const lookup = useBibleLookup(query, pref.translation, activeScope, allTranslations);
  const interpreted = lookup?.kind === 'reference' ? lookup.interpreted : '';
  const searchResults = lookup?.kind === 'search' ? lookup.results : null;
  const hits = searchResults?.hits ?? [];
  const searching = query.trim().length >= 2 && lookup?.kind !== 'reference';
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
  useEffect(() => { if (lookup?.kind === 'reference' && lookup.passage.slides.length) pickTyped(lookup.passage.slides); }, [lookup]);

  function selectHit(hit: BibleHit, more: boolean) {
    if (hit.translation && hit.translation !== pref.translation) choose({ translation: hit.translation, parallel: pref.parallel === hit.translation ? '' : pref.parallel });
    if (more) picks.add(hit); else picks.choose([hit]);
  }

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

  const currentFav = reference
    ? bookmarks.favourites.find(f => f.reference.toLowerCase() === reference.toLowerCase() && f.translation === pref.translation && (f.parallel ?? '') === pref.parallel) ?? null
    : null;

  async function toggleFavourite() {
    if (!reference) return;
    if (currentFav) await bookmarks.deleteFavourite(currentFav.id);
    else await bookmarks.saveFavourite(reference, pref.translation, pref.parallel || undefined, pref.look);
  }

  async function pickBookmark(item: BibleBookmark, goLive: boolean) {
    choose({ translation: item.translation, parallel: item.parallel ?? '', look: item.look });
    setQuery(item.reference);
    setTab('browse');
    if (goLive && live) {
      const built = scriptureItem(item.reference, item.translation, item.parallel, item.look, pref.background);
      onAir.start(built.id, item.reference, '');
      try {
        await onInsert(built, 'live');
        void bookmarks.recordRecent(item.reference, item.translation, item.parallel, item.look);
        setStatus('');
      } catch (e) { setStatus(String(e)); }
    }
  }

  async function show(target?: PassageSlide) {
    if (!reference) return;
    const at = target ? placeLabel(target, outline) : label(picks.picks[0]);
    if (onAir.following) { onAir.cueNow(at); return; }
    const item = build();
    onAir.start(item.id, reference, at);
    try {
      await onInsert(item, 'live');
      void bookmarks.recordRecent(reference, pref.translation, pref.parallel || undefined, pref.look);
      setStatus('');
    } catch (e) { setStatus(String(e)); }
  }

  async function add(where: Where) {
    try {
      await onInsert(build(), where);
      void bookmarks.recordRecent(reference, pref.translation, pref.parallel || undefined, pref.look);
      setStatus(`Added ${reference} ${where === 'end' ? 'to the end' : 'after the item on air'}.`);
    } catch (e) { setStatus(String(e)); }
  }

  async function step(action: VerseStep) {
    if (!reference) return;
    try {
      const stepped = await stepBibleReference(reference, pref.translation, action);
      picks.choose(stepped.places);
      if (onAir.following && layout.follow) onAir.cueAfterSave(stepped.reference, stepped.focusLabel);
      setStatus('');
    } catch (e) { setStatus(String(e)); }
  }

  function keys(e: KeyboardEvent<HTMLElement>) {
    const target = e.target as HTMLElement;
    if ((e.ctrlKey || e.metaKey) && !e.altKey && reference) {
      if (e.key === 'ArrowRight') { e.preventDefault(); void step(e.shiftKey ? 'append_next' : 'next_verse'); return; }
      if (e.key === 'ArrowLeft') { e.preventDefault(); void step(e.shiftKey ? 'shrink_end' : 'prev_verse'); return; }
    }
    if (e.key !== 'Enter' || target.closest('button, select, textarea, [role="dialog"] [role="dialog"]') || (target instanceof HTMLInputElement && target.type !== 'text' && target.type !== 'search')) return;
    e.preventDefault();
    if (reference) void show();
    else if (hits.length) selectHit(hits[0], false);
  }

  const none = !reference || !live;
  return <Modal onDismiss={onClose}>
    <section className="compact-modal bible-dialog" role="dialog" aria-modal="true" aria-label="Bible" onKeyDown={keys}>
      <header className="bible-dialog-head"><Icon name="bible"/><h2>Bible</h2><button type="button" className="icon-button" aria-label="Close" onClick={onClose}><Icon name="close"/></button></header>
      <div className="bible-dialog-body" ref={split.box} style={{ gridTemplateColumns: `minmax(0, 1fr) 9px ${split.column}` }}>
        <div className="bible-finder">
          <SearchBar query={query} onQuery={q => { setQuery(q); if (q.trim()) setTab('browse'); }} onClear={() => { setQuery(''); picks.clear(); }} bibles={bibles} translation={pref.translation} parallel={pref.parallel}
            onVersion={(translation, parallel) => choose({ translation, parallel })} interpreted={interpreted} results={searchResults} searching={searching}
            scope={activeScope} onScope={setScope} allTranslations={allTranslations} onAllTranslations={setAllTranslations}
            currentBook={outline?.[picks.view.book] ? { index: picks.view.book, name: outline[picks.view.book].name } : null}
            onHit={selectHit}/>
          <div className="bible-tabs" role="tablist" aria-label="Bible finder mode">
            <button type="button" role="tab" aria-selected={tab === 'browse'} onClick={() => setTab('browse')}>Browse</button>
            <button type="button" role="tab" aria-selected={tab === 'recent'} onClick={() => setTab('recent')}><Icon name="history"/>Recent ({bookmarks.recents.length})</button>
            <button type="button" role="tab" aria-selected={tab === 'favourites'} onClick={() => setTab('favourites')}><Icon name="star"/>Favourites ({bookmarks.favourites.length})</button>
          </div>
          {tab === 'browse'
            ? <PassageGrid outline={outline} picks={picks} hits={searching ? hits : []} liveVerse={onAirPlace && onAirPlace.book === picks.view.book && onAirPlace.chapter === picks.view.chapter ? onAirPlace.verse : null}/>
            : <SavedPassages mode={tab} items={tab === 'recent' ? bookmarks.recents : bookmarks.favourites} bibles={bibles}
                onPick={(item, go) => void pickBookmark(item, go)}
                onClear={tab === 'recent' ? () => void bookmarks.clearRecents() : undefined}
                onDelete={tab === 'favourites' ? id => void bookmarks.deleteFavourite(id) : undefined}/>}
        </div>
        <div className="bible-split" role="separator" aria-orientation="vertical" aria-label="Resize the slides" tabIndex={0} onPointerDown={split.start} onKeyDown={split.keys}/>
        <SlidesPanel passage={passage} reference={reference} config={lookConfig} background={background} onAir={onAirPlace} size={layout.previewSize} onSize={previewSize => changeLayout({ previewSize })}
          follow={layout.follow} onFollow={follow => changeLayout({ follow })} following={onAir.following}
          favourite={!!currentFav} onToggleFavourite={() => void toggleFavourite()} onStep={action => void step(action)}
          onSlide={(slide, double) => { if (double || (onAir.following && layout.follow)) void show(slide); }}>
          <LookTiles config={config} sample={passage?.slides[0]?.text ?? 'For God so loved the world'} media={media} look={pref.look} onLook={look => choose({ look })} onEditLooks={onEditLooks}
            background={pref.background} onBackground={bg => choose({ background: bg })}/>
          <div className="bible-actions">
            <button type="button" className="primary-action bible-show" disabled={none} onClick={() => void show()}>Show now</button>
            <div className="bible-add">
              <button type="button" disabled={none} onClick={() => void add('end')}>Add to the end</button>
              <button type="button" disabled={none} onClick={() => void add('live')}>Add after the item on air</button>
            </div>
          </div>
          {(status || !live) && <p className="field-hint bible-status" role="status">{live ? status : 'Load a service first.'}</p>}
        </SlidesPanel>
      </div>
    </section>
  </Modal>;
}
