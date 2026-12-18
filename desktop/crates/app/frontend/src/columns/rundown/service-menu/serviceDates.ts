import type { Service } from '../../../api/models';
import { locale } from '../../../i18n';

export const when = (ms: number) => new Date(ms).toLocaleString(locale(), { weekday: 'short', month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' });
export const day = (ms: number) => new Date(ms).toLocaleDateString(locale(), { weekday: 'short', month: 'short', day: 'numeric' });
export const itemCount = (service: Service) => service.items.filter(item => item.content.kind !== 'header').length;
