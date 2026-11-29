import type { ItemContent, ServiceItem } from '../../../api/models';

export type Change = (item: ServiceItem) => ServiceItem;
export type ContentChange = (change: (content: ItemContent) => ItemContent) => void;
export type ContentOf<K extends ItemContent['kind']> = Extract<ItemContent, { kind: K }>;
