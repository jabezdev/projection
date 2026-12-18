import { useCallback, useEffect, useRef, useState, type MutableRefObject } from 'react';
import type { LiveService, Service, ServiceItem } from '../api/models';
import { editHistory, stepEdit, type History } from '../api/history';
import { insertItems, moveItems, removeItems, replaceItem } from './schedule';
import { copyItem } from './serviceItems';
import { insertPart, sectionsOf, withoutEmptySections } from './templates';
import type { ServiceTemplate } from '../api/models';
import { sameValue } from '../api/serviceSave';
import { t } from '../i18n';

type Props = {
  live: LiveService | null;
  serviceRef: MutableRefObject<Service | null>;
  saveQueue: MutableRefObject<Promise<void>>;
  persist: (service: Service) => Promise<void>;
  adopt: (service: Service) => void;
  activeItemId?: string | null;
  outputsShown: boolean;
  confirm: (message: string, action: string) => Promise<boolean>;
};

export function useServiceActions({ live, serviceRef, saveQueue, persist, adopt, activeItemId, outputsShown, confirm }: Props) {
  const [history, setHistory] = useState<History>({});
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState('');
  const noticeTimer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const onAir = useRef({ activeItemId, outputsShown });
  useEffect(() => { onAir.current = { activeItemId, outputsShown }; }, [activeItemId, outputsShown]);
  const serviceId = live?.service.id;
  const refreshHistory = useCallback(async (id: string) => {
    const next = await editHistory(id);
    if (serviceRef.current?.id === id) setHistory(next);
  }, [serviceRef]);
  useEffect(() => {
    if (!serviceId) return;
    let disposed = false;
    void editHistory(serviceId).then(next => { if (!disposed) setHistory(next); }, () => {});
    return () => { disposed = true; };
  }, [serviceId, live]);
  useEffect(() => () => clearTimeout(noticeTimer.current), []);
  function announce(message: string) {
    setNotice(message);
    clearTimeout(noticeTimer.current);
    noticeTimer.current = setTimeout(() => setNotice(''), 6000);
  }
  async function change(id: string, update: (service: Service) => Service, message?: string) {
    setBusy(true);
    try {
      await saveQueue.current;
      const current = serviceRef.current;
      if (!current || current.id !== id) throw new Error(t("The loaded service changed. Reopen this action in the current service."));
      const next = update(current);
      if (sameValue(next, current)) return;
      await persist(next);
      await refreshHistory(id);
      if (message) announce(message);
    } finally { setBusy(false); }
  }
  function requiredId() {
    const id = serviceRef.current?.id;
    if (!id) throw new Error(t("Create or select a service first."));
    return id;
  }
  const insert = (id: string, items: ServiceItem[], after: string | null) => change(id, s => ({ ...s, items: insertItems(s.items, items, after) }), t("Item added"));
  const move = (id: string, target: string, before: boolean) => change(requiredId(), s => ({ ...s, items: moveItems(s.items, id, target, before) }), t("Schedule reordered"));
  const duplicate = (id: string) => change(requiredId(), s => {
    const item = s.items.find(i => i.id === id);
    if (!item) throw new Error(t("This item was removed."));
    return { ...s, items: insertItems(s.items, [copyItem(item)], id) };
  }, t("Item duplicated"));
  async function remove(id: string, withItems = false) {
    const expectedService = serviceRef.current?.id;
    await saveQueue.current;
    const service = serviceRef.current;
    if (!service || service.id !== expectedService) throw new Error(t("The loaded service changed. Reopen this action in the current service."));
    const section = withItems ? sectionsOf(service.items).find(s => s.header.id === id) : undefined;
    const doomed = section ? service.items.slice(section.start, section.end) : service.items.filter(i => i.id === id);
    if (onAir.current.outputsShown && doomed.some(i => i.id === onAir.current.activeItemId) && !(await confirm(t("This removes the item on air. The output will switch to the first remaining item. Remove it?"), t("Remove")))) return;
    await change(service.id, s => ({ ...s, items: removeItems(s.items, id, withItems) }), t("Removed from this service"));
  }
  const saveItem = (id: string, item: ServiceItem, original: ServiceItem) => change(id, s => ({ ...s, items: replaceItem(s.items, item, original) }), t("Item saved for this service"));
  const addPart = (template: ServiceTemplate, partId: string) => change(requiredId(), s => ({ ...s, items: insertPart(s.items, template, partId).items }), t("Template part added"));
  const removeEmpty = () => change(requiredId(), s => ({ ...s, items: withoutEmptySections(s.items) }), t("Empty sections removed"));
  async function step(redo: boolean) {
    if (busy || !serviceId) return;
    setBusy(true);
    try {
      await saveQueue.current;
      if (serviceRef.current?.id !== serviceId) return;
      const result = await stepEdit('service', serviceId, redo);
      if (result.service) adopt(result.service);
      setHistory(result.history);
      setNotice('');
    } finally { setBusy(false); }
  }
  return { history, busy, notice, change, insert, move, duplicate, remove, saveItem, addPart, removeEmpty, step };
}
