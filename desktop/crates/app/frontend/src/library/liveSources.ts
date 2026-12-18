import type { IconName } from '../ui/Icons';
import type { CaptureKind, CaptureSource } from '../api/models';

export const KIND_NAME: Record<CaptureKind, string> = { screen: 'Screen', window: 'Window', camera: 'Camera', ndi: 'NDI source', phone: 'Phone or laptop', web: 'Web page', slideshow: 'PowerPoint show' };
export const ITEM_NAME: Record<CaptureKind, string> = { screen: 'Screen capture', window: 'Window capture', camera: 'Camera or capture card', ndi: 'NDI source', phone: 'Phone or laptop video', web: 'Web page', slideshow: 'PowerPoint slide show' };
export const KIND_ICON: Record<CaptureKind, IconName> = { screen: 'capture', window: 'capture', camera: 'camera', ndi: 'ndi', phone: 'phone', web: 'web', slideshow: 'live' };
export const LIVE_KINDS: CaptureKind[] = ['camera', 'ndi', 'phone'];
export const CAMERA_MODES = ['1280x720@30', '1920x1080@30', '1280x720@60', '960x540@30', '640x480@30'] as const;
export const WEB_SIZES = ['1280x720', '1920x1080'] as const;

export const isScreenKind = (kind: CaptureKind) => kind === 'screen' || kind === 'window';
export const sourceNeedsStepControls = (source: CaptureSource) => source.kind === 'web' && /docs\.google\.com\/presentation|canva\.com/i.test(source.id);
