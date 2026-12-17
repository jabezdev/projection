import { createContext, useContext } from 'react';
import type { ServiceItem, SongItem } from '../../api/models';

export const ServiceItemsContext = createContext<ServiceItem[]>([]);

export function useSongSource(itemId: string): SongItem | null {
  const content = useContext(ServiceItemsContext).find(item => item.id === itemId)?.content;
  return content?.kind === 'song' ? content : null;
}
