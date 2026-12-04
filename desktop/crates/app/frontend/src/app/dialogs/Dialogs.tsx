import { invoke } from '../../api/tauri';
import type { InputBindings } from '../../api/input';
import type { MediaFile, ServiceItem, Song, SongVersion } from '../../api/models';
import type { OutputConfig } from '../../output/outputState';
import { readPreference } from '../../api/bible';
import { captureItem, mediaItem, scriptureItem, songItem, textItem, withPartLyrics } from '../../service/serviceItems';
import { mergeDetails } from '../../service/serviceDetails';
import type { SearchResult } from '../../library/search';
import SettingsScreen from '../../screens/settings/SettingsScreen';
import LibraryScreen from '../../screens/library/LibraryScreen';
import SongEditor from '../../screens/song-editor/SongEditor';
import ItemEditorScreen from '../../screens/item-editor/ItemEditorScreen';
import PresentationEditor from '../../screens/presentation/PresentationEditor';
import PartEditor from '../../modals/part-editor/PartEditor';
import ServiceDetailsDialog from '../../modals/service-details/ServiceDetailsDialog';
import QuickSearch from '../../modals/quick-search/QuickSearch';
import BibleDialog from '../../modals/bible/BibleDialog';
import ThemesScreen from '../../screens/themes/ThemesScreen';
import ThemePicker from '../../screens/themes/ThemePicker';
import { themesChanged } from '../../screens/themes/useThemeList';
import { MotionEditor } from '../../screens/motion-editor';
import { saveTheme } from '../../api/themes';
import MiniLibrary, { type LibraryPick } from '../../columns/rundown/insert/MiniLibrary';
import type { Destination, Operator } from '../operator';
import type { Dialogs as DialogState } from './useDialogs';

type Props = { operator: Operator; dialogs: DialogState; config: OutputConfig; onConfig: (config: OutputConfig) => Promise<void>; bindings: InputBindings | null };

export default function Dialogs({ operator, dialogs, config, onConfig, bindings }: Props) {
  const { live, program, serviceRef, media, outputsShown, run, actions, confirm, catalog } = operator;
  const { settings, songEditor, partEditor, itemEditor, details, insertion, slides } = dialogs;
  const liveSource = outputsShown ? live?.items.find(i => i.id === program?.active_item_id) : undefined;
  const liveItem = liveSource && liveSource.kind.kind === 'text' ? { id: liveSource.id, title: liveSource.title || 'item' } : null;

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
    const item = choice.kind === 'text' ? textItem() : choice.kind === 'scripture' ? scriptureItem('', preference.translation, preference.parallel) : captureItem(choice.source);
    dialogs.setInsertion(null);
    dialogs.setItemEditor({ item, serviceId: destination.serviceId, creating: destination });
  }
  async function savePart(itemId: string, occurrence: number, lyrics: string) {
    const original = partEditor?.original;
    const versionId = live?.items.find(i => i.id === itemId)?.song?.version_id;
    if (!partEditor || !original || original.content.kind !== 'song' || !versionId) throw new Error('The song changed. Reopen its part editor.');
    const version = await invoke<SongVersion>('get_song_version', { id: versionId });
    return actions.saveItem(partEditor.serviceId, { ...original, content: { ...withPartLyrics(original.content, version, occurrence, lyrics), kind: 'song' } }, original);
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
    {partEditor && <PartEditor part={partEditor} onClose={() => dialogs.setPartEditor(null)} onSave={part => run(async () => { await savePart(part.itemId, part.occurrence, part.lyrics); dialogs.setPartEditor(null); })}/>}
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
    {slides && <PresentationEditor images={media} onClose={() => dialogs.setSlides(null)} onSave={async item => { await actions.insert(slides.serviceId, [item], slides.after); dialogs.setSlides(null); }}/>}
    {dialogs.quickSearch && <QuickSearch songs={catalog.songs} media={media} canAdd={!!live} onClose={() => dialogs.setQuickSearch(false)} onAdd={addResult}/>}
    {dialogs.library && <div hidden={!!songEditor}><LibraryScreen songs={catalog.songs} media={media} confirm={confirm} onClose={() => dialogs.setLibrary(false)} onCatalogChanged={catalog.refresh}
      onNewSong={() => dialogs.setSongEditor({})} onEditSong={id => void run(() => dialogs.editLibrarySong(id))} onAdd={live ? addResult : undefined}/></div>}
    {dialogs.themes && <div hidden={!!dialogs.themeEditor}><ThemesScreen confirm={confirm} liveItem={liveItem} onEdit={dialogs.setThemeEditor} onClose={() => dialogs.setThemes(false)}/></div>}
    {dialogs.themeEditor && <MotionEditor key={dialogs.themeEditor.id} theme={dialogs.themeEditor} onClose={() => dialogs.setThemeEditor(null)}
      onSave={theme => void run(async () => { await saveTheme(theme); dialogs.setThemeEditor(theme); themesChanged(); })}/>}
    {dialogs.themePick && <ThemePicker itemId={dialogs.themePick} title={live?.items.find(i => i.id === dialogs.themePick)?.title || 'item'} current={live?.items.find(i => i.id === dialogs.themePick)?.theme_id}
      onEditThemes={() => { dialogs.setThemePick(null); dialogs.setThemes(true); }} onClose={() => dialogs.setThemePick(null)} onError={message => void run(async () => { throw new Error(message); })}/>}
    {dialogs.bible && <BibleDialog service={live?.service ?? null} onClose={() => dialogs.setBible(false)} onAdd={async (item, show) => {
      const current = serviceRef.current;
      if (!current) throw new Error('Load a service first.');
      const after = show && program?.active_item_id && current.items.some(i => i.id === program.active_item_id) ? program.active_item_id : current.items.at(-1)?.id ?? null;
      await actions.insert(current.id, [item], after);
      if (show) await invoke('cue', { itemId: item.id, index: 0 });
    }}/>}
  </>;
}
