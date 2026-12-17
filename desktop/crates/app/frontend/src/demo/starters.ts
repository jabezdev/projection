import type { Element, Starter } from '../api/layout';

const box = (id: string, name: string, x: number, y: number, w: number, h: number, field: string, text: string, style: Record<string, string>): Element => ({ id, name, x, y, w, h, style, content: { type: 'text', text, field } });

export const demoStarters: Starter[] = [
  { id: 'starter.lower-name', name: 'Name bar', layout: { kind: 'lower_third', elements: [
    { id: 'panel', name: 'Bar', x: 80, y: 790, w: 560, h: 140, style: { boxColor: '#000000', boxOpacity: '75' }, build: { kind: 'slide_right', ms: 450 }, content: { type: 'shape', radius: 0 } },
    box('name', 'Name', 115, 800, 520, 70, 'name', 'Jane Doe', { size: '3.6', align: 'left', vertical: 'center' }),
    box('role', 'Role', 115, 868, 520, 50, 'role', 'Worship leader', { size: '2.2', align: 'left', vertical: 'top', color: '#d8d8d8' }),
  ] } },
  { id: 'starter.slide-plain', name: 'Plain text', layout: { kind: 'slide', elements: [box('text', 'Text', 50, 80, 900, 840, 'text', 'Slide text', { size: '6', align: 'center', vertical: 'center' })] } },
  { id: 'starter.slide-title', name: 'Title slide', layout: { kind: 'slide', elements: [
    box('title', 'Title', 80, 330, 840, 200, 'title', 'Welcome', { size: '8', align: 'center', vertical: 'center' }),
    box('subtitle', 'Subtitle', 80, 540, 840, 100, 'subtitle', 'Sunday morning service', { size: '3', align: 'center', vertical: 'center' }),
  ] } },
];
