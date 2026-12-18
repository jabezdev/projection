import { useState, type ReactNode } from 'react';
import { invoke } from '../../api/tauri';
import { readPreference } from '../../api/bible';
import type { Service, Song } from '../../api/models';
import { buildItems, type Built } from '../../service/plan/build';
import { commitPlan } from '../../service/plan/commit';
import { checkReferences } from '../../service/plan/references';
import type { Plan } from '../../service/plan/types';
import ImportPlanDialog from './ImportPlanDialog';

type Options = { onCreated: (service: Service) => Promise<void>; onError: (message: string) => void };

export function usePlanImport({ onCreated, onError }: Options): { dialogs: ReactNode; open: () => void } {
  const [songs, setSongs] = useState<Song[] | null>(null);
  const open = () => void invoke<Song[]>('list_songs', { includeArchived: false }).then(setSongs).catch(e => onError(String(e)));
  async function build(plan: Plan, references: string[]): Promise<Built> {
    const known = await checkReferences(references);
    const preference = readPreference();
    return buildItems(plan, { songs: songs ?? [], translation: preference.translation, references: text => known.get(text) });
  }
  async function create(title: string, scheduledAtMs: number, built: Built, keep: Set<string>) {
    const items = built.items.filter(item => keep.has(item.id));
    const service = await commitPlan(title, scheduledAtMs, items, built.newSongs.filter(n => keep.has(n.itemId)));
    setSongs(null);
    await onCreated(service);
  }
  const dialogs = songs && <ImportPlanDialog build={build} create={create} onClose={() => setSongs(null)}/>;
  return { dialogs, open };
}
