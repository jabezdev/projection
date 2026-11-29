import type { MutableRefObject } from 'react';
import type { LiveService, MediaFile, Service } from '../api/models';
import type { ProgramState } from '../api/useEngine';
import type { useServiceActions } from '../service/useServiceActions';
import type { Catalog } from './useCatalog';

export type Destination = { serviceId: string; after: string | null };
export type Insertion = Destination & { top: number; left: number; where: string };

export type Operator = {
  live: LiveService | null;
  program: ProgramState | null;
  serviceRef: MutableRefObject<Service | null>;
  saveQueue: MutableRefObject<Promise<void>>;
  media: MediaFile[];
  outputsShown: boolean;
  run: (work: () => Promise<unknown>) => Promise<void>;
  actions: ReturnType<typeof useServiceActions>;
  confirm: (message: string, action: string) => Promise<boolean>;
  catalog: Catalog;
};
