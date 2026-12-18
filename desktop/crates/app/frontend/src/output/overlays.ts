import { useCallback, useEffect, useState } from 'react';
import { invoke, listen } from '../api/tauri';
import type { OutputConfig } from './outputState';

export type OverlayTargets =
  | { mode: 'audience_only' }
  | { mode: 'all_audience' }
  | { mode: 'all_outputs' }
  | { mode: 'selected'; outputs: string[] };

export type OverlayAnchor = 'top_left' | 'top_center' | 'top_right' | 'center' | 'bottom_left' | 'bottom_center' | 'bottom_right';
export type MessageStyle = 'banner' | 'ticker' | 'corner';
export type MessagePosition = 'top' | 'bottom' | 'top_left' | 'top_right' | 'bottom_left' | 'bottom_right';
export type MessageSeverity = 'normal' | 'notice' | 'urgent';
export type AnnouncementDisplayMode = 'fullscreen' | 'banner' | 'corner_card';

export type MessageTemplate = {
  id: string;
  name: string;
  template: string;
  style: MessageStyle;
  position: MessagePosition;
  severity: MessageSeverity;
  durationSecs: number;
  tickerPasses: number;
  tickerSpeed: number;
  targets: OverlayTargets;
};

export type MessageHistoryEntry = {
  text: string;
  templateId?: string;
  style: MessageStyle;
  position: MessagePosition;
  severity: MessageSeverity;
  durationSecs: number;
  tickerPasses: number;
  tickerSpeed: number;
  targets: OverlayTargets;
  sentAtMs: number;
};

export type AudienceMessageRequest = {
  id: string;
  text: string;
  style: MessageStyle;
  position: MessagePosition;
  severity: MessageSeverity;
  duration_ms: number;
  ticker_passes: number;
  ticker_speed: number;
  targets: OverlayTargets;
};

export type ActiveAudienceMessage = {
  id: string;
  text: string;
  style: MessageStyle;
  position: MessagePosition;
  severity: MessageSeverity;
  started_at_ms: number;
  expires_at_ms?: number;
  ticker_passes: number;
  ticker_speed: number;
  targets: OverlayTargets;
};

export type PropKind =
  | { kind: 'logo_badge'; path: string; scale_pct: number; opacity: number }
  | { kind: 'clock'; format_24h: boolean; show_seconds: boolean; label: string }
  | { kind: 'countdown'; label: string }
  | { kind: 'text_banner'; text: string; subtext: string }
  | { kind: 'ticker'; text: string; speed: number }
  | { kind: 'image'; path: string; scale_pct: number; opacity: number };

export type PropStyle = {
  background: string;
  backgroundOpacity: number;
  color: string;
  accent: string;
  fontSizePct: number;
};

export type PropDef = {
  id: string;
  name: string;
  content: PropKind;
  anchor: OverlayAnchor;
  marginX: number;
  marginY: number;
  style: PropStyle;
  locked: boolean;
  autoClearSecs?: number;
  targets: OverlayTargets;
};

export type ActiveProp = {
  prop_id: string;
  locked: boolean;
  started_at_ms: number;
  expires_at_ms?: number;
};

export type AnnouncementSlide = {
  id: string;
  title: string;
  body: string;
  imagePath?: string;
  durationSecs?: number;
  enabled: boolean;
};

export type AnnouncementLoop = {
  id: string;
  name: string;
  intervalSecs: number;
  shuffle: boolean;
  displayMode: AnnouncementDisplayMode;
  stopOnCue: boolean;
  targets: OverlayTargets;
  slides: AnnouncementSlide[];
};

export type ActiveAnnouncement = {
  loop_id: string;
  slide_index: number;
  slide_count: number;
  playing: boolean;
  interval_ms: number;
  slide_durations_ms?: number[];
  next_advance_at_ms?: number;
  shuffle: boolean;
  stop_on_cue: boolean;
  targets: OverlayTargets;
};

export type AnnouncementControl =
  | { type: 'pause' }
  | { type: 'resume' }
  | { type: 'stop' }
  | { type: 'next' }
  | { type: 'prev' }
  | { type: 'jump'; index: number };

export type LogoSettings = {
  backgroundColor: string;
  fit: OutputConfig['backgroundFit'];
  scalePct: number;
  standbyText: string;
  showWhenIdle: boolean;
  watermarkEnabled: boolean;
  watermarkAnchor: OverlayAnchor;
  watermarkScalePct: number;
  watermarkOpacity: number;
};

export type SignageSettings = {
  enabled: boolean;
  loopId?: string;
  title: string;
  tagline: string;
  showClock: boolean;
  clock24h: boolean;
  showLogo: boolean;
  showLiveStatus: boolean;
  mirrorLive: boolean;
  showAlerts: boolean;
};

export type OverlaysConfig = {
  version: number;
  templates: MessageTemplate[];
  history: MessageHistoryEntry[];
  props: PropDef[];
  announcements: AnnouncementLoop[];
  logo: LogoSettings;
  signage: SignageSettings;
};

export type SignageStatus = {
  enabled: boolean;
  listening: boolean;
  error: string | null;
  nameUrl: string;
  addressUrls: string[];
  qrSvg: string | null;
};

export const defaultLogoSettings: LogoSettings = {
  backgroundColor: '#000000',
  fit: 'contain',
  scalePct: 75,
  standbyText: '',
  showWhenIdle: false,
  watermarkEnabled: false,
  watermarkAnchor: 'bottom_right',
  watermarkScalePct: 12,
  watermarkOpacity: 70,
};

export const defaultSignageSettings: SignageSettings = {
  enabled: false,
  loopId: 'loop-preservice',
  title: 'Welcome',
  tagline: '',
  showClock: true,
  clock24h: false,
  showLogo: true,
  showLiveStatus: true,
  mirrorLive: false,
  showAlerts: true,
};

export const defaultOverlaysConfig: OverlaysConfig = {
  version: 1,
  templates: [
    { id: 'tpl-nursery', name: 'Nursery call', template: 'Parent of child #{code}, please come to the Nursery', style: 'corner', position: 'top_right', severity: 'notice', durationSecs: 45, tickerPasses: 0, tickerSpeed: 120, targets: { mode: 'audience_only' } },
    { id: 'tpl-parking', name: 'Parking alert', template: 'Owner of vehicle {plate}, please move your car', style: 'ticker', position: 'bottom', severity: 'urgent', durationSecs: 0, tickerPasses: 3, tickerSpeed: 120, targets: { mode: 'audience_only' } },
    { id: 'tpl-announcement', name: 'Scrolling notice', template: '{message}', style: 'ticker', position: 'bottom', severity: 'normal', durationSecs: 0, tickerPasses: 2, tickerSpeed: 110, targets: { mode: 'audience_only' } },
    { id: 'tpl-welcome', name: 'Silence phones', template: 'Welcome! Please silence mobile phones during the service.', style: 'banner', position: 'bottom', severity: 'normal', durationSecs: 20, tickerPasses: 0, tickerSpeed: 120, targets: { mode: 'audience_only' } },
  ],
  history: [],
  props: [
    { id: 'prop-logo-bug', name: 'Church logo bug', content: { kind: 'logo_badge', path: '', scale_pct: 11, opacity: 75 }, anchor: 'bottom_right', marginX: 2.5, marginY: 3, style: { background: '#121316', backgroundOpacity: 84, color: '#ffffff', accent: '#f4b942', fontSizePct: 2.6 }, locked: true, targets: { mode: 'all_audience' } },
    { id: 'prop-clock', name: 'Corner clock', content: { kind: 'clock', format_24h: false, show_seconds: false, label: '' }, anchor: 'top_right', marginX: 2.5, marginY: 3, style: { background: '#121316', backgroundOpacity: 84, color: '#ffffff', accent: '#f4b942', fontSizePct: 2.4 }, locked: true, targets: { mode: 'audience_only' } },
    { id: 'prop-countdown', name: 'Service countdown', content: { kind: 'countdown', label: 'Starting soon' }, anchor: 'bottom_center', marginX: 3, marginY: 5, style: { background: '#121316', backgroundOpacity: 84, color: '#ffffff', accent: '#f4b942', fontSizePct: 3.2 }, locked: false, targets: { mode: 'audience_only' } },
    { id: 'prop-welcome-strap', name: 'Guest Wi-Fi', content: { kind: 'text_banner', text: 'Welcome to Sunday Service', subtext: 'Guest Wi-Fi available in the foyer' }, anchor: 'bottom_left', marginX: 3, marginY: 4.5, style: { background: '#121316', backgroundOpacity: 84, color: '#ffffff', accent: '#f4b942', fontSizePct: 2.6 }, locked: false, autoClearSecs: 20, targets: { mode: 'audience_only' } },
  ],
  announcements: [
    {
      id: 'loop-preservice',
      name: 'Pre-service announcements',
      intervalSecs: 8,
      shuffle: false,
      displayMode: 'fullscreen',
      stopOnCue: true,
      targets: { mode: 'audience_only' },
      slides: [
        { id: 'ann-1', title: 'Welcome to Sunday Service', body: 'We are glad you are here today. Service begins shortly.', enabled: true },
        { id: 'ann-2', title: 'Midweek Prayer & Bible Study', body: 'Wednesdays at 7:00 PM in the Fellowship Hall. Everyone is welcome.', enabled: true },
        { id: 'ann-3', title: 'Coffee & Fellowship', body: 'Stay after the service for coffee and refreshments in the foyer.', enabled: true },
      ],
    },
  ],
  logo: defaultLogoSettings,
  signage: defaultSignageSettings,
};

export function extractTokens(template: string): string[] {
  const out: string[] = [];
  for (const match of template.matchAll(/\{([^{}]+)\}|<>/g)) {
    const token = match[0] === '<>' ? 'value' : match[1].trim();
    if (token && !out.includes(token)) out.push(token);
  }
  return out;
}

export function fillTemplate(template: string, values: Record<string, string>): string {
  return template
    .replace(/\{([^{}]+)\}/g, (full, raw) => {
      const key = String(raw).trim();
      return key in values ? values[key].trim() : full;
    })
    .replace(/<>/g, () => (values.value ?? '').trim())
    .replace(/\s+/g, ' ')
    .trim();
}

export function useOverlaysConfig(onError?: (message: string) => void) {
  const [config, setConfig] = useState<OverlaysConfig>(defaultOverlaysConfig);
  const load = useCallback(() => {
    void invoke<OverlaysConfig>('get_overlays_config').then(value => { if (value) setConfig(value); }).catch(e => onError?.(String(e)));
  }, [onError]);

  useEffect(() => {
    let disposed = false;
    let cleanup: (() => void) | undefined;
    void listen<OverlaysConfig>('overlays:changed', ({ payload }) => {
      if (!disposed && payload) setConfig(payload);
    }).then(unlisten => {
      if (disposed) unlisten();
      else cleanup = unlisten;
    });
    load();
    return () => { disposed = true; cleanup?.(); };
  }, [load]);

  const save = useCallback(async (next: OverlaysConfig) => {
    const saved = await invoke<OverlaysConfig>('save_overlays_config', { config: next });
    setConfig(saved);
    return saved;
  }, []);

  return { config, save, reload: load };
}
