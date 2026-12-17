import { invoke } from './tauri';

export type LayoutKind = 'slide' | 'lower_third' | 'stage';
export type LookChanges = Record<string, string>;
export type BuildKind = 'fade' | 'slide_up' | 'slide_down' | 'slide_left' | 'slide_right' | 'zoom' | 'lines';
export type Build = { kind: BuildKind; delayMs?: number; ms?: number };
export type ImageFit = 'contain' | 'cover' | 'stretch';
export type ElementContent =
  | { type: 'text'; text: string; field?: string }
  | { type: 'image'; path: string; fit?: ImageFit }
  | { type: 'qr'; data: string }
  | { type: 'shape'; radius?: number };
export type Element = {
  id: string; name: string; x: number; y: number; w: number; h: number;
  rotation?: number; opacity?: number; hidden?: boolean; locked?: boolean;
  style?: LookChanges; build?: Build; content: ElementContent;
};
export type Layout = { kind: LayoutKind; style?: LookChanges; variables?: Record<string, string>; slideStyles?: Record<string, LookChanges>; elements: Element[] };
export type Starter = { id: string; name: string; layout: Layout };

export const listLayoutStarters = () => invoke<Starter[]>('list_layout_starters');
export const previewLayout = (layout: Layout, time?: number) => invoke<string>('preview_layout', { layout, time });
