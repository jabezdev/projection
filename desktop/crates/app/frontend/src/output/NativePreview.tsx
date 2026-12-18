import { useEffect, useRef, useState } from 'react';
import { invoke, isTauri, listen } from '../api/tauri';
import { useVideoPoster } from '../library/useVideoPoster';
import { coverChanged, monitorOverlays, visibleMonitorRect, type MonitorRect } from './monitorVisibility';
import { t } from '../i18n';

type Target = 'projection' | 'confidence' | 'style' | 'confidence-style';
export function NativePreview({ target, label }: { target: Target; label: string }) {
  const [url, setUrl] = useState('');
  useEffect(() => {
    let disposed = false;
    let cleanup: (() => void) | undefined;
    let current = '';
    let requested = 0;
    const load = () => {
      const request = ++requested;
      invoke<ArrayBuffer>('get_output_preview', { target }).then(bytes => {
        if (disposed || request !== requested || !(bytes instanceof ArrayBuffer || ArrayBuffer.isView(bytes))) return;
        const next = URL.createObjectURL(new Blob([bytes], { type: 'image/jpeg' }));
        if (current) URL.revokeObjectURL(current);
        current = next;
        setUrl(next);
      }).catch(() => {  });
    };
    void listen<{ target: string }>('output:preview', ({ payload }) => { if (payload.target === target) load(); })
      .then(unlisten => { if (disposed) unlisten(); else cleanup = unlisten; })
      .catch(console.error);
    load();
    return () => { disposed = true; cleanup?.(); if (current) URL.revokeObjectURL(current); };
  }, [target]);
  return url ? <img className="native-preview" src={url} alt={label} draggable={false}/> : <div className="native-preview is-empty" role="img" aria-label={label}/>;
}

export function VideoPosterPreview({ path }: { path: string }) {
  const poster = useVideoPoster(path);
  return poster ? <img className="native-preview" src={poster} alt={t("Confidence video")} draggable={false}/> : <div className="native-preview is-empty" role="img" aria-label={t("Confidence video")}/>;
}

export function LiveMonitor({ target, label }: { target: 'projection' | 'confidence'; label: string }) {
  const element = useRef<HTMLDivElement>(null);
  const [live, setLive] = useState(isTauri);
  useEffect(() => {
    const node = element.current;
    if (!node || !live) return;
    let disposed = false;
    let frame = 0;
    let sent = 'unsent';
    let overlays = monitorOverlays();
    const send = (rect: MonitorRect | null) => {
      const key = JSON.stringify(rect);
      if (key === sent) return;
      sent = key;
      invoke<boolean>('set_output_monitor', { target, rect }).then(available => {
        if (!available && !disposed) setLive(false);
      }).catch(console.error);
    };
    const update = () => {
      frame = 0;
      if (disposed) return;
      overlays = monitorOverlays();
      send(visibleMonitorRect(node, overlays));
    };
    const schedule = () => { if (!frame) frame = requestAnimationFrame(update); };
    const onScroll = (event: Event) => {
      const scroller = event.target;
      if (!(scroller instanceof HTMLElement) || scroller.contains(node)) {
        schedule();
        return;
      }
      for (const overlay of overlays) {
        if (scroller.contains(overlay)) { schedule(); return; }
      }
    };
    const resize = new ResizeObserver(() => { if (frame) cancelAnimationFrame(frame); update(); });
    resize.observe(node);
    const mutations = new MutationObserver(records => { if (coverChanged(records) && !visibleMonitorRect(node)) send(null); schedule(); });
    mutations.observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['style', 'class', 'hidden', 'aria-modal', 'data-covers-monitors'] });
    window.addEventListener('resize', schedule);
    window.addEventListener('scroll', onScroll, { capture: true, passive: true });
    document.addEventListener('visibilitychange', schedule);
    schedule();
    return () => {
      disposed = true;
      if (frame) cancelAnimationFrame(frame);
      resize.disconnect();
      mutations.disconnect();
      window.removeEventListener('resize', schedule);
      window.removeEventListener('scroll', onScroll, true);
      document.removeEventListener('visibilitychange', schedule);
      send(null);
    };
  }, [target, live]);
  return <div ref={element} className="live-monitor"><NativePreview target={target} label={label}/></div>;
}
