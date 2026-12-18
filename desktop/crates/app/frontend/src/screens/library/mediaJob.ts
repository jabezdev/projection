import { useEffect, useRef, useState } from 'react';
import { invoke, isTauri } from '../../api/tauri';

export type JobStatus = { running: boolean; label: string; progress: number; mediaId: string | null; error: string | null; cancelled: boolean };
export type JobRange = { startMs: number; endMs: number };
export type MediaJob = { status: JobStatus | null; start: (id: string, range?: JobRange) => Promise<void>; extractAudio: (id: string) => Promise<void>; cancel: () => void };

export function useMediaJob(onFinished: (status: JobStatus) => void): MediaJob {
  const [status, setStatus] = useState<JobStatus | null>(null);
  const [active, setActive] = useState(false);
  const finished = useRef(onFinished);
  useEffect(() => { finished.current = onFinished; });
  useEffect(() => {
    if (!isTauri()) return;
    void invoke<JobStatus>('media_job_status').then(current => { if (current.running) { setStatus(current); setActive(true); } }).catch(() => {});
  }, []);
  useEffect(() => {
    if (!active) return;
    const timer = window.setInterval(() => {
      void invoke<JobStatus>('media_job_status').then(current => {
        setStatus(current);
        if (!current.running) { setActive(false); finished.current(current); }
      }).catch(() => {});
    }, 700);
    return () => window.clearInterval(timer);
  }, [active]);
  const start = async (id: string, range?: JobRange) => {
    await invoke('start_media_job', { id, startMs: range?.startMs ?? null, endMs: range?.endMs ?? null });
    setStatus({ running: true, label: 'Starting…', progress: 0, mediaId: null, error: null, cancelled: false });
    setActive(true);
  };
  const extractAudio = async (id: string) => {
    await invoke('extract_audio', { id });
    setStatus({ running: true, label: 'Extracting audio…', progress: 0, mediaId: null, error: null, cancelled: false });
    setActive(true);
  };
  return { status, start, extractAudio, cancel: () => { void invoke('cancel_media_job'); } };
}

export type MediaInfoData = {
  durationMs: number | null; width: number; height: number; fps: number; videoCodec: string | null; audioCodec: string | null;
  alpha: boolean; bitrateKbps: number | null; sizeBytes: number; heavy: string[]; canConvert: boolean; canExtractAudio: boolean;
};

export function useMediaInfo(id: string, enabled: boolean): MediaInfoData | null {
  const [loaded, setLoaded] = useState<{ id: string; info: MediaInfoData | null } | null>(null);
  useEffect(() => {
    if (!enabled || !isTauri()) return;
    let current = true;
    void invoke<MediaInfoData>('media_info', { id }).then(info => { if (current) setLoaded({ id, info }); }).catch(() => { if (current) setLoaded({ id, info: null }); });
    return () => { current = false; };
  }, [id, enabled]);
  return loaded?.id === id ? loaded.info : null;
}

export const clock = (ms: number | null) => {
  if (ms === null) return '';
  const total = Math.round(ms / 1000);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, '0')}`;
};

export function formatBytes(bytes: number): string {
  if (!bytes) return '';
  if (bytes >= 1_000_000_000) return `${(bytes / 1_000_000_000).toFixed(2)} GB`;
  if (bytes >= 1_000_000) return `${(bytes / 1_000_000).toFixed(1)} MB`;
  if (bytes >= 1_000) return `${Math.round(bytes / 1_000)} KB`;
  return `${bytes} B`;
}
