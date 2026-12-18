import { invoke } from '../../api/tauri';
import type { InputBindings } from '../../api/input';
import type { MediaFile, ServiceItem, Song } from '../../api/models';
import type { OutputConfig } from '../../output/outputState';
import type { OutputsConfig } from '../../output/outputs';
import type { Screens } from '../../columns/outputs/screens/useScreens';
import MultiviewModal from '../../modals/multiview/MultiviewModal';
import { readPreference } from '../../api/bible';
import { captureItem, mediaItem, scriptureItem, songItem, textItem } from '../../service/serviceItems';
import { mergeDetails } from '../../service/serviceDetails';
import type { SearchResult } from '../../library/search';
import SettingsScreen from '../../screens/settings/SettingsScreen';
import LibraryScreen from '../../screens/library/LibraryScreen';
import SongEditor from '../../screens/song-editor/SongEditor';
import ItemEditorScreen from '../../screens/item-editor/ItemEditorScreen';
import PresentationEditor from '../../screens/presentation/PresentationEditor';
import ServiceDetailsDialog from '../../modals/service-details/ServiceDetailsDialog';
import QuickSearch from '../../modals/quick-search/QuickSearch';
import RoomDialog from '../../modals/room/RoomDialog';
import type { RoomSummary } from '../../api/room';
import BibleDialog from '../../modals/bible/BibleDialog';
import ThemesScreen from '../../screens/themes/ThemesScreen';
import { themesChanged } from '../../screens/themes/useThemeList';
import { MotionEditor } from '../../screens/motion-editor';
import { saveTheme } from '../../api/themes';
import MiniLibrary, { type LibraryPick } from '../../columns/rundown/insert/MiniLibrary';
import type { Destination, Operator } from '../operator';
import type { Dialogs as DialogState } from './useDialogs';

type Props = {
  operator: Operator; dialogs: DialogState; config: OutputConfig; onConfig: (config: OutputConfig) => Promise<void>;
  bindings: InputBindings | null; outputs: OutputsConfig; screens: Screens; subStep: number; subSteps: number;
  onStepSubSlide: (delta: number) => void; roomSummary: RoomSummary;
};

export default function Dialogs({ operator, dialogs, config, onConfig, bindings, outputs, screens, subStep, subSteps, onStepSubSlide, roomSummary }: Props) {
  const { live, program, serviceRef, media, outputsShown, run, actions, confirm, catalog } = operator;
  const { settings, songEditor, itemEditor, details, insertion, slides } = dialogs;

  async function appendToService(item: ServiceItem, missing: string) {
    const current = serviceRef.current;
    if (!current) throw new Error(missing);
    await actions.insert(current.id, [item], current.items.at(-1)?.id ?? null);
  }
  const addResult = (result: SearchResult) => result.kind === 'song' ? appendToService(songItem(result.song), 'Create or select a service first.') : appendToService(mediaItem(result.media), 'Select a service first.');
  async function pick(choice: LibraryPick, destination: Destination) {
    if (choice.kind === 'song' || choice.kind === 'media') {
      await actions.insert(destination.serviceId, [choice.kind === 'song' ? songItem(choice.song) : mediaItem(choice.media)], destination.after);
      dialogs.setInsertion(null);
      return;
    }
    const preference = readPreference();
    const item = choice.kind === 'text' ? textItem() : choice.kind === 'scripture' ? scriptureItem('', preference.translation, preference.parallel, preference.look, preference.background) : captureItem(choice.source);
    dialogs.setInsertion(null);
    dialogs.setItemEditor({ item, serviceId: destination.serviceId, creating: destination });
  }
  async function saveSong(song: Song) {
    if (!songEditor) return;
    const saved = await invoke<Song>(songEditor.song ? 'update_song' : 'create_song', { song: songEditor.song ? { ...song, id: songEditor.song.id } : song });
    dialogs.setSongEditor({ ...songEditor, song: saved });
    await catalog.refresh();
    if (songEditor.destination) await actions.insert(songEditor.destination.serviceId, [songItem(saved)], songEditor.destination.after);
    dialogs.setSongEditor(null);
  }

  return <>
    {settings && <SettingsScreen config={config} onChange={onConfig} bindings={bindings} initialTab={settings.tab} onClose={() => dialogs.setSettings(null)}/>}
    {dialogs.multiview && <MultiviewModal outputs={outputs} screens={screens} subStep={subStep} subSteps={subSteps} onStepSubSlide={onStepSubSlide}
      onConfigure={() => { dialogs.setMultiview(false); dialogs.setSettings({ tab: 'outputs' }); }} onClose={() => dialogs.setMultiview(false)}/>}
    {songEditor && <SongEditor backgrounds={media} song={songEditor.song} heading={songEditor.song ? 'Library song' : 'New library song'} onClose={() => dialogs.setSongEditor(null)} onStepped={catalog.refresh} onSave={saveSong}/>}
    {itemEditor && <ItemEditorScreen key={itemEditor.item.id} isNew={!!itemEditor.creating} item={itemEditor.item} songs={catalog.songs} media={media} activeItemId={outputsShown ? program?.active_item_id : null} onClose={() => dialogs.setItemEditor(null)} onSave={async item => {
      if (itemEditor.creating) await actions.insert(itemEditor.serviceId, [item], itemEditor.creating.after);
      else await actions.saveItem(itemEditor.serviceId, item, itemEditor.item);
      dialogs.setItemEditor(null);
    }}/>}
    {details && <ServiceDetailsDialog service={details} onClose={() => dialogs.setDetails(null)} onSave={async patch => {
      await actions.change(details.id, mergeDetails(details, patch), 'Service details saved');
      dialogs.setDetails(null);
    }}/>}
    {insertion && <MiniLibrary top={insertion.top} left={insertion.left} where={insertion.where} songs={catalog.songs} media={media} onClose={() => dialogs.setInsertion(null)} onPick={choice => pick(choice, insertion)}
      onImport={async () => { await invoke<MediaFile[]>('import_media_files'); await catalog.refresh(); }}
      onSlides={() => { dialogs.setSlides(insertion); dialogs.setInsertion(null); }} onNewSong={() => { dialogs.setSongEditor({ destination: insertion }); dialogs.setInsertion(null); }}/>}
    {dialogs.room && <RoomDialog summary={roomSummary} canAdd={!!live} onClose={() => dialogs.setRoom(false)}
      onSettings={() => { dialogs.setRoom(false); dialogs.setSettings({ tab: 'remote' }); }}
      onMedia={async (file, toService) => { await catalog.refresh(); if (toService) await appendToService(mediaItem(file), 'Select a service first.'); }}
      onPdf={name => { const current = serviceRef.current; if (!current) return; dialogs.setRoom(false); dialogs.setSlides({ serviceId: current.id, after: current.items.at(-1)?.id ?? null, pdf: name }); }}/>}
    {slides && <PresentationEditor pdfName={slides.pdf} images={media} onClose={() => dialogs.setSlides(null)} onSave={async item => { await actions.insert(slides.serviceId, [item], slides.after); dialogs.setSlides(null); }}/>}
    {dialogs.quickSearch && <QuickSearch songs={catalog.songs} media={media} canAdd={!!live} bindings={bindings} onClose={() => dialogs.setQuickSearch(false)} onAdd={addResult}/>}
    {dialogs.library && <div hidden={!!songEditor}><LibraryScreen songs={catalog.songs} media={media} confirm={confirm} onClose={() => dialogs.setLibrary(false)} onCatalogChanged={catalog.refresh}
      onNewSong={() => dialogs.setSongEditor({})} onEditSong={id => void run(() => dialogs.editLibrarySong(id))} onAdd={live ? addResult : undefined}/></div>}
    {dialogs.themes && <div hidden={!!dialogs.themeEditor}><ThemesScreen confirm={confirm} onEdit={dialogs.setThemeEditor} onClose={() => dialogs.setThemes(false)}/></div>}
    {dialogs.themeEditor && <MotionEditor key={dialogs.themeEditor.id} theme={dialogs.themeEditor} onClose={() => dialogs.setThemeEditor(null)}
      onSave={theme => void run(async () => { await saveTheme(theme); dialogs.setThemeEditor(theme); themesChanged(); })}/>}
    {dialogs.bible && <BibleDialog live={live} activeItemId={program?.active_item_id ?? null} activeStep={program?.active_step_index ?? null} media={media} config={config}
      onClose={() => dialogs.setBible(false)} onEditLooks={() => { dialogs.setBible(false); dialogs.setSettings({ tab: 'bible' }); }}
      onInsert={async (item, where) => {
        const current = serviceRef.current;
        if (!current) throw new Error('Load a service first.');
        const onAir = program?.active_item_id && current.items.some(i => i.id === program.active_item_id) ? program.active_item_id : null;
        await actions.insert(current.id, [item], where === 'live' && onAir ? onAir : current.items.at(-1)?.id ?? null);
      }}
      onSave={async (item, original) => { const current = serviceRef.current; if (current) await actions.saveItem(current.id, item, original); }}
      onCue={async (itemId, index) => { await invoke('cue', { itemId, index }); }}/>}
  </>;
}
