import { invoke, isTauri } from './tauri';
import { DEMO_LIVE_SOURCES } from '../demo/service';
import type { CaptureKind, CaptureSource } from './models';

export type SenderLink = { slot: number; name: string | null; screen: boolean; url: string; qr_svg: string | null };
export type Senders = { enabled: boolean; listening: boolean; error: string | null; links: SenderLink[] };
export type WebAddress = { label: string; steps: boolean; video: boolean };

export async function listInputSources(kind: CaptureKind): Promise<CaptureSource[]> {
  if (!isTauri()) return DEMO_LIVE_SOURCES.filter(s => s.kind === kind);
  return invoke<CaptureSource[]>('list_input_sources', { kind });
}

export async function getSenders(): Promise<Senders> {
  if (!isTauri()) return { enabled: false, listening: false, error: null, links: [1, 2, 3, 4].map(slot => ({ slot, name: null, screen: false, url: `https://192.168.1.20:8443/send?slot=${slot}&key=demo`, qr_svg: null })) };
  return invoke<Senders>('get_senders');
}

export async function setSendersEnabled(enabled: boolean): Promise<void> {
  if (isTauri()) await invoke('set_senders_enabled', { enabled });
}

export async function checkWebAddress(address: string): Promise<WebAddress> {
  if (isTauri()) return invoke<WebAddress>('check_web_address', { address });
  const text = address.trim();
  if (!text) throw new Error('Paste the address of a web page, a YouTube video, Google Slides or Canva design');
  try { return { label: new URL(text.includes('://') ? text : `https://${text}`).hostname.replace(/^www\./, ''), steps: /docs\.google\.com\/presentation|canva\.com/.test(text), video: /youtu/.test(text) }; }
  catch { throw new Error(`"${text}" is not a web address`); }
}

export async function pressWebKey(id: string, key: 'next' | 'previous' | 'reload'): Promise<void> {
  if (isTauri()) await invoke('web_page_key', { id, key });
}
