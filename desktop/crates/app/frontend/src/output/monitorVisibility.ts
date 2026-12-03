export type MonitorRect = { x: number; y: number; width: number; height: number };

const OVERLAYS = '.modal-backdrop, [aria-modal="true"], [data-covers-monitors]';
const COVER_ATTRIBUTES = new Set(['hidden', 'aria-modal', 'data-covers-monitors']);

export function coverChanged(records: MutationRecord[]): boolean {
  return records.some(record => record.type === 'attributes'
    ? COVER_ATTRIBUTES.has(record.attributeName ?? '') || (record.target as Element).matches(OVERLAYS)
    : [...record.addedNodes].some(added => added.nodeType === 1 && ((added as Element).matches(OVERLAYS) || !!(added as Element).querySelector(OVERLAYS))));
}

export function monitorOverlays() {
  return document.querySelectorAll<HTMLElement>(OVERLAYS);
}

export function visibleMonitorRect(node: HTMLElement, overlays = monitorOverlays()): MonitorRect | null {
  if (document.visibilityState !== 'visible') return null;
  const box = node.getBoundingClientRect();
  if (box.width < 2 || box.height < 2) return null;
  const inside = (outer: DOMRect) => box.left >= outer.left - .5 && box.top >= outer.top - .5 && box.right <= outer.right + .5 && box.bottom <= outer.bottom + .5;
  if (!inside(new DOMRect(0, 0, window.innerWidth, window.innerHeight))) return null;
  for (let parent = node.parentElement; parent; parent = parent.parentElement) {
    const style = getComputedStyle(parent);
    if (parent.hidden || style.display === 'none' || style.visibility === 'hidden') return null;
    if (style.overflow !== 'visible' && !inside(parent.getBoundingClientRect())) return null;
  }
  for (const overlay of overlays) {
    if (overlay.closest('[hidden]')) continue;
    const style = getComputedStyle(overlay);
    if (style.display === 'none' || style.visibility === 'hidden') continue;
    const cover = overlay.getBoundingClientRect();
    if (cover.width > 0 && cover.height > 0 && cover.left < box.right && cover.right > box.left && cover.top < box.bottom && cover.bottom > box.top) return null;
  }
  const scale = window.devicePixelRatio || 1;
  const x = Math.round(box.left * scale), y = Math.round(box.top * scale);
  return { x, y, width: Math.round(box.right * scale) - x, height: Math.round(box.bottom * scale) - y };
}
