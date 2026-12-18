import { useCallback, useEffect, useRef, useState } from 'react';
import { invoke, listen } from './tauri';
import { startOfToday, type LiveService, type MediaFile, type Service } from './models';
import type { MotionState } from './motion';
import type { ActiveAnnouncement, ActiveAudienceMessage, ActiveProp, AudienceMessageRequest } from '../output/overlays';
import { sameValue, ServiceSaves } from './serviceSave';
import { describeIssue, type Issue } from './issues';

export type DisplayMode = 'logo' | 'black' | 'clear' | 'live';
export type Background = { kind: 'image' | 'video' | 'shader'; path: string };
export type ProgramState = {
  display?: DisplayMode;
  mode: 'manual' | 'automated' | 'external';
  active_item_id: string | null;
  next_item_id: string | null;
  active_step_index: number | null;
  output_sub_step?: number;
  active_text: string;
  active_parallel?: string;
  active_caption?: string;
  background: Background | null;
  stage?: StageState;
  cleared?: Cleared;
  frozen?: boolean;
  can_restore?: boolean;
  motion?: MotionState;
  layered?: MotionState[];
  advance_at_ms?: number;
  audience_message?: ActiveAudienceMessage | null;
  audience_queue?: AudienceMessageRequest[];
  active_props?: ActiveProp[];
  announcements?: ActiveAnnouncement[];
};
export type Layer = 'background' | 'slide' | 'audio' | 'messages' | 'graphics' | 'lower_third' | 'overlays';
export type Cleared = Record<Layer, boolean>;
export type LayerCommand = { type: 'clear_layer'; payload: { layer: Layer } } | { type: 'clear_all' } | { type: 'toggle_black' } | { type: 'restore_clears' } | { type: 'set_frozen'; payload: { frozen: boolean } };
export type StageTimer = { duration_ms: number; remaining_ms: number; running_since_ms: number | null };
export type StageState = { message: string; timer: StageTimer | null };
export type TimerAction = { type: 'start'; duration_ms: number } | { type: 'pause' } | { type: 'resume' } | { type: 'adjust'; delta_ms: number } | { type: 'clear' };
export const timerRemaining = (timer: StageTimer, now = Date.now()) => timer.running_since_ms == null ? timer.remaining_ms : timer.remaining_ms - Math.max(0, now - timer.running_since_ms);
type EngineSnapshot = { program_state: ProgramState; version: number; service: LiveService | null };
const keepStage = (old: ProgramState | null, next: ProgramState) => old?.stage && sameValue(old.stage, next.stage) ? { ...next, stage: old.stage } : next;

type EngineEvent =
  | { type: 'service_changed'; payload: { service: LiveService | null; version: number } }
  | { type: 'program_changed'; payload: { program_state: ProgramState; version: number } }
  | { type: 'error'; payload: { source: string; message: string; recoverable: boolean } };

export function useEngine() {
  const [live, setLive] = useState<LiveService | null>(null);
  const [services, setServices] = useState<Service[]>([]);
  const [program, setProgram] = useState<ProgramState | null>(null);
  const [media, setMedia] = useState<MediaFile[]>([]);
  const [issue, setIssue] = useState<Issue | null>(null);
  const setError = useCallback((message: string) => setIssue(message ? describeIssue(message) : null), []);
  const saveQueue = useRef(Promise.resolve());
  const serviceRef = useRef<Service | null>(null);
  const pendingSaves = useRef(0);
  const serviceSaves = useRef(new ServiceSaves());
  const run = useCallback(async (work: () => Promise<unknown>) => { setError(''); try { await work(); } catch (e) { setError(String(e)); } }, [setError]);
  useEffect(() => {
    let disposed = false;
    let cleanup: (() => void) | undefined;
    (async () => {
      const unlisten = await listen<EngineEvent>('engine:event', ({ payload }) => {
        if (disposed) return;
        if (payload.type === 'service_changed') {
          serviceSaves.current.observe(payload.payload.service?.service ?? null);
          if (!pendingSaves.current) {
            serviceRef.current = payload.payload.service?.service ?? null;
            setLive(payload.payload.service);
            const updated = payload.payload.service?.service;
            if (updated) setServices(old => old.map(s => s.id === updated.id ? updated : s));
          }
        }
        if (payload.type === 'program_changed') setProgram(old => keepStage(old, payload.payload.program_state));
        if (payload.type === 'error') setIssue(describeIssue(payload.payload.message, payload.payload.source));
      });
      if (disposed) { unlisten(); return; }
      cleanup = unlisten;
      await invoke('freeze_past_services', { todayStartsAtMs: startOfToday() });
      const [snapshot, list, assets] = await Promise.all([invoke<EngineSnapshot>('get_engine_snapshot'), invoke<Service[]>('list_services'), invoke<MediaFile[]>('list_media')]);
      if (disposed) return;
      setProgram(snapshot.program_state); setLive(snapshot.service); serviceRef.current = snapshot.service?.service ?? null;
      setServices(list); setMedia(assets);
    })().catch(e => { if (!disposed) setError(String(e)); });
    const saves = serviceSaves.current;
    return () => { disposed = true; cleanup?.(); saves.clear(); };
  }, [setError]);
  const persist = useCallback((updated: Service) => {
    const loaded = serviceRef.current?.id === updated.id;
    serviceRef.current = updated; pendingSaves.current++;
    setServices(old => old.map(s => s.id === updated.id ? updated : s));
    const task = saveQueue.current.then(async () => {
      const observed = loaded ? serviceSaves.current.expect(updated) : null;
      try { await Promise.all([invoke('save_service', { service: updated }), observed?.applied]); }
      finally { observed?.cancel(); }
    });
    saveQueue.current = task.catch(e => setError(String(e))).finally(async () => {
      pendingSaves.current--;
      if (!pendingSaves.current) {
        try {
          const snapshot = await invoke<EngineSnapshot>('get_engine_snapshot');
          if (!pendingSaves.current) { serviceRef.current = snapshot.service?.service ?? null; setLive(snapshot.service); }
        } catch (e) { setError(String(e)); }
      }
    });
    return task;
  }, [setError]);
  const adopt = useCallback((updated: Service) => {
    if (serviceRef.current?.id === updated.id) serviceRef.current = updated;
    setServices(old => old.map(s => s.id === updated.id ? updated : s));
    void saveQueue.current.then(() => invoke<EngineSnapshot>('get_engine_snapshot')).then(s => { if (!pendingSaves.current) setLive(s.service); });
  }, []);
  return { live, serviceRef, services, setServices, program, media, setMedia, issue, setError, run, persist, adopt, saveQueue };
}
