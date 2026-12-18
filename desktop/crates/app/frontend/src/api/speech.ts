import { useEffect, useState } from 'react';
import { invoke, isTauri, listen } from './tauri';

export type CaptionMode = 'original' | 'translated' | 'both';
export type SpeechSettings = {
  microphone: string; sttUrl: string; sttKey: string; sttModel: string; language: string; vocabulary: string; serverProgram: string; serverModel: string;
  captions: boolean; captionMode: CaptionMode; captionRows: number; verses: boolean; follow: boolean; commands: boolean; wakeWord: string;
  translateUrl: string; translateKey: string; translateTo: string; aiUrl: string; aiKey: string; aiModel: string; sendOffComputer: boolean;
  voice: string; speechRate: number; duckMusic: boolean;
};
export type Suggestion = { id: number; reference: string; confidence: number; complete: boolean };
export type SpeechStatus = { listening: boolean; starting: boolean; heard: string; error: string | null; suggestions: Suggestion[]; speaking: boolean };
export type SpeechModel = { id: string; label: string; file: string; megabytes: number; englishOnly: boolean; note: string; installed: boolean; path: string };
export type Download = { id: string; received: number; total: number; done: boolean; error: string | null };
export type PlanStep = { step: { action: string } & Record<string, unknown>; label: string };
export type Plan = { say: string; steps: PlanStep[]; activeItemId: string | null };
export type Design = { name: string; changes: Record<string, string> };

export function useSpeechStatus(): SpeechStatus | null {
  const [status, setStatus] = useState<SpeechStatus | null>(null);
  useEffect(() => {
    if (!isTauri()) return;
    let disposed = false;
    let cleanup: (() => void) | undefined;
    void listen<SpeechStatus>('speech:status', ({ payload }) => { if (!disposed) setStatus(payload); }).then(unlisten => { if (disposed) unlisten(); else cleanup = unlisten; });
    void invoke<SpeechStatus>('get_speech_status').then(value => { if (!disposed) setStatus(current => current ?? value); }).catch(console.error);
    return () => { disposed = true; cleanup?.(); };
  }, []);
  return status;
}

export function useSpeechSettings() {
  const [settings, setSettings] = useState<SpeechSettings | null>(null);
  const [error, setError] = useState('');
  useEffect(() => { void invoke<SpeechSettings>('get_speech_settings').then(setSettings).catch(e => setError(String(e))); }, []);
  const change = async (patch: Partial<SpeechSettings>) => {
    if (!settings) return;
    const next = { ...settings, ...patch };
    setSettings(next);
    try { setSettings(await invoke<SpeechSettings>('set_speech_settings', { settings: next })); setError(''); } catch (e) { setError(String(e)); }
  };
  return { settings, change, error };
}

export const remoteAddress = (url: string) => /^https?:\/\/(localhost|127\.|10\.|192\.168\.|\[::1\])/i.test(url.trim()) || /^https?:\/\/[^/]*\.local(:|\/|$)/i.test(url.trim());
