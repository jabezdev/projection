import { useState } from 'react';
import type { Service, ServiceItem, Song } from '../../api/models';
import type { PartEdit } from '../../modals/part-editor/PartEditor';
import type { Theme } from '../../api/motion';
import { invoke } from '../../api/tauri';
import { headerItem } from '../../service/serviceItems';
import { overlayOpen } from '../../ui/overlayOpen';
import type { Destination, Insertion, Operator } from '../operator';

export type SongEditing = { song?: Song; destination?: Destination };
export type PartEditing = PartEdit & { original: ServiceItem; serviceId: string };
export type ItemEditing = { item: ServiceItem; serviceId: string; creating?: Destination };

export function useDialogs({ live, serviceRef, catalog }: Operator) {
  const [settings, setSettings] = useState<{ tab?: string } | null>(null);
  const [library, setLibrary] = useState(false);
  const [songEditor, setSongEditor] = useState<SongEditing | null>(null);
  const [partEditor, setPartEditor] = useState<PartEditing | null>(null);
  const [itemEditor, setItemEditor] = useState<ItemEditing | null>(null);
  const [details, setDetails] = useState<Service | null>(null);
  const [insertion, setInsertion] = useState<Insertion | null>(null);
  const [slides, setSlides] = useState<Destination | null>(null);
  const [quickSearch, setQuickSearch] = useState(false);
  const [bible, setBible] = useState(false);
  const [themes, setThemes] = useState(false);
  const [themeEditor, setThemeEditor] = useState<Theme | null>(null);
  const [themePick, setThemePick] = useState<string | null>(null);
  const [themesReload, setThemesReload] = useState(0);

  async function openLibrary() { await catalog.refresh(); setLibrary(true); }
  async function openQuickSearch() { if (overlayOpen()) return; await catalog.refresh(); setQuickSearch(true); }
  async function openService(itemId?: string) {
    await catalog.refresh();
    const service = serviceRef.current;
    if (!service) return;
    if (!itemId) { setDetails(structuredClone(service)); return; }
    const item = service.items.find(i => i.id === itemId);
    if (item) setItemEditor({ item: structuredClone(item), serviceId: service.id });
  }
  async function openInsert(after: string | null, anchor: HTMLElement) {
    const service = serviceRef.current;
    if (!service) return;
    const box = anchor.getBoundingClientRect();
    const where = after === service.items.at(-1)?.id ? 'At the end of the service' : after ? `After “${live?.items.find(i => i.id === after)?.title || 'item'}”` : 'At the top of the service';
    await catalog.refresh();
    if (serviceRef.current?.id !== service.id) return;
    setInsertion({ serviceId: service.id, after, where, top: Math.max(12, Math.min(box.bottom + 4, window.innerHeight - 520)), left: Math.max(12, Math.min(box.left, window.innerWidth - 580)) });
  }
  function addSection(after: string | null) {
    const service = serviceRef.current;
    if (!service) return;
    setItemEditor({ item: headerItem('New section'), serviceId: service.id, creating: { serviceId: service.id, after } });
  }
  function editPart(part: PartEdit) {
    const service = serviceRef.current;
    const item = service?.items.find(i => i.id === part.itemId);
    if (service && item) setPartEditor({ ...part, original: structuredClone(item), serviceId: service.id });
  }
  async function editLibrarySong(id: string) { setSongEditor({ song: await invoke<Song>('get_song', { id }) }); }

  return {
    settings, setSettings, library, setLibrary, songEditor, setSongEditor, partEditor, setPartEditor, itemEditor, setItemEditor,
    details, setDetails, insertion, setInsertion, slides, setSlides, quickSearch, setQuickSearch, bible, setBible,
    themes, setThemes, themeEditor, setThemeEditor, themePick, setThemePick, themesReload, setThemesReload,
    openLibrary, openQuickSearch, openService, openInsert, addSection, editPart, editLibrarySong,
  };
}

export type Dialogs = ReturnType<typeof useDialogs>;
