import { itemById } from '../../data/service';

export const item = itemById('announce');
export const slides = [...item.slides.map(s => s.text), 'Baptism class\nSunday after service, room 2'];
export const head = (text: string) => text.split('\n')[0];
export const rest = (text: string) => text.split('\n').slice(1).join('\n');
