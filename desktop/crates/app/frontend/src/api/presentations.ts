import { invoke, isTauri } from './tauri';
import type { CaptureSource } from './models';

export type ChosenDocument = { name: string; notes: string };
export type TextDocument = { title: string; steps: string[]; notes: string; left_out: number };
export type SlideshowState = { slide: number; count: number; ended: boolean };
export type SlideshowStep = 'next' | 'previous' | 'first' | 'last' | number;

const DESKTOP_ONLY = 'Importing PowerPoint, Word and Google Slides files needs the desktop app';

export async function chooseOfficeDocument(): Promise<ChosenDocument | null> {
  if (!isTauri()) throw new Error(DESKTOP_ONLY);
  return invoke<ChosenDocument | null>('choose_office_document');
}

export async function importDocumentText(): Promise<TextDocument | null> {
  if (!isTauri()) throw new Error(DESKTOP_ONLY);
  return invoke<TextDocument | null>('import_document_text');
}

export async function importGoogleSlides(address: string): Promise<ChosenDocument> {
  if (!isTauri()) throw new Error(DESKTOP_ONLY);
  return invoke<ChosenDocument>('import_google_slides', { address });
}

export async function chooseSlideshow(): Promise<CaptureSource | null> {
  if (!isTauri()) throw new Error('Driving PowerPoint needs the desktop app on Windows');
  return invoke<CaptureSource | null>('choose_slideshow');
}

export async function stepSlideshow(id: string, step: SlideshowStep): Promise<void> {
  if (isTauri()) await invoke('slideshow_step', { id, step: String(step) });
}

export async function getSlideshowState(id: string): Promise<SlideshowState | null> {
  return isTauri() ? invoke<SlideshowState | null>('slideshow_state', { id }) : null;
}
