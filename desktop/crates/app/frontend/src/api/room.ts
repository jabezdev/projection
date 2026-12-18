import { useCallback, useEffect, useState } from 'react';
import { invoke, listen } from './tauri';

export type ChatMessage = { id: number; device: string; name: string; from_operator: boolean; text: string; at_ms: number; read: boolean; seen: boolean };
export type UploadKind = 'image' | 'video' | 'audio' | 'pdf';
export type Upload = { id: number; name: string; kind: UploadKind; size: number; from: string; guest: boolean; at_ms: number };
export type QuestionStatus = 'pending' | 'approved' | 'hidden' | 'answered';
export type Question = { id: number; name: string; text: string; status: QuestionStatus; votes: number; at_ms: number };
export type PollView = { id: number; question: string; options: string[]; open: boolean; counts: number[] | null; total: number };
export type Audience = { poll: PollView | null; qa_open: boolean; questions: Question[] };
export type RoomSummary = { unread: number; uploads: number; questions: number; last_id: number; last_message: [string, string] | null };
export type RoomView = { summary: RoomSummary; chat: ChatMessage[]; uploads: Upload[]; audience: Audience; phones: { id: string; name: string }[] };

export const emptySummary: RoomSummary = { unread: 0, uploads: 0, questions: 0, last_id: 0, last_message: null };
export const emptyRoom: RoomView = { summary: emptySummary, chat: [], uploads: [], audience: { poll: null, qa_open: false, questions: [] }, phones: [] };

export const roomCount = (summary: RoomSummary) => summary.unread + summary.uploads + summary.questions;

export function useRoomSummary(): RoomSummary {
  const [summary, setSummary] = useState(emptySummary);
  useEffect(() => {
    let disposed = false;
    let cleanup: (() => void) | undefined;
    void listen<RoomSummary>('room:changed', ({ payload }) => { if (!disposed) setSummary(payload); }).then(unlisten => {
      if (disposed) unlisten();
      else cleanup = unlisten;
    });
    return () => { disposed = true; cleanup?.(); };
  }, []);
  return summary;
}

export function useRoom(summary: RoomSummary): [RoomView, () => Promise<void>] {
  const [room, setRoom] = useState(emptyRoom);
  const refresh = useCallback(() => invoke<RoomView | undefined>('get_room').then(view => setRoom(view ?? emptyRoom)), []);
  useEffect(() => { void refresh(); }, [refresh, summary]);
  return [room, refresh];
}

export const roomCommand = (command: string, args?: Record<string, unknown>) => invoke<unknown>(command, args);
