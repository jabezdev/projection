import { useState } from 'react';
import { invoke } from '../../../api/tauri';
import type { Service } from '../../../api/models';
import { copyItem } from '../../../service/serviceItems';
import { t } from '../../../i18n';

type Options = {
  project: Service | null;
  persist: (service: Service) => Promise<void>;
  onLoad: (serviceId: string) => Promise<boolean>;
  onListChanged: () => Promise<void>;
  confirm: (message: string, action: string) => Promise<boolean>;
  onError: (message: string) => void;
  onLoaded: () => void;
};

export function useServiceCommands({ project, persist, onLoad, onListChanged, confirm, onError, onLoaded }: Options) {
  const [working, setWorking] = useState(false);
  async function act(work: () => Promise<unknown>) {
    if (working) return;
    setWorking(true);
    try { await work(); } catch (error) { onError(String(error)); } finally { setWorking(false); }
  }
  async function load(id: string) { if (await onLoad(id)) onLoaded(); }
  async function rename(id: string, title: string) {
    const change = (service: Service) => ({ ...service, title });
    if (project?.id === id) await persist(change(project));
    else await invoke('save_service', { service: change(await invoke<Service>('get_service', { serviceId: id })) });
    await onListChanged();
  }
  async function duplicate(service: Service, open = false) {
    const created = await invoke<Service>('create_service', { title: `${service.title} (copy)`, scheduledAtMs: Date.now() });
    const items = service.items.map(copyItem).map(item => item.content.kind === 'song' ? { ...item, content: { ...item.content, versionId: undefined } } : item);
    if (items.length) await invoke('save_service', { service: { ...created, items } });
    await onListChanged();
    if (open) await load(created.id);
  }
  async function addDemo() {
    const service = await invoke<Service>('add_demo_service');
    await onListChanged();
    return service;
  }
  async function end(service: Service) {
    if (!(await confirm(t("End “{title}”? Its songs keep the words they have now, even if the library changes later.", { title: service.title }), t("End service")))) return;
    await invoke('end_service', { serviceId: service.id }); await onListChanged();
  }
  async function remove(service: Service) {
    if (!(await confirm(t("Delete “{title}”? This cannot be undone.", { title: service.title }), t("Delete")))) return;
    await invoke('delete_service', { serviceId: service.id }); await onListChanged();
  }
  return { working, act, load, rename, duplicate, addDemo, end, remove };
}

export type ServiceCommands = ReturnType<typeof useServiceCommands>;
