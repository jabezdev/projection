import type { Service } from '../../../api/models';

export const when = (ms: number) => new Date(ms).toLocaleString(undefined, { weekday: 'short', month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' });
export const itemCount = (service: Service) => service.items.filter(item => item.content.kind !== 'header').length;
