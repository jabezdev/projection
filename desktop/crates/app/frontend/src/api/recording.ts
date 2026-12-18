import { invoke } from './tauri';

export type RecordingSource =
  | { kind: 'input'; device: string | null }
  | { kind: 'program' };

export type RecordingMarker = {
  at_ms: number;
  label: string;
  kind: string;
};

export type RecordingConfig = {
  source: RecordingSource;
  folder: string | null;
  auto_markers: boolean;
};

export type RecordingStatus = {
  active: boolean;
  paused: boolean;
  elapsed_ms: number;
  bytes_written: number;
  level: number;
  file_path: string | null;
  source_label: string;
  markers: RecordingMarker[];
  error: string | null;
};

export type RecordingEntry = {
  file_name: string;
  path: string;
  bytes: number;
  duration_ms: number;
  modified_ms: number;
  markers: RecordingMarker[];
};

export const IDLE_RECORDING_STATUS: RecordingStatus = {
  active: false,
  paused: false,
  elapsed_ms: 0,
  bytes_written: 0,
  level: 0,
  file_path: null,
  source_label: '',
  markers: [],
  error: null,
};

export const RECORDING_CHANGED_EVENT = 'palto:recording-changed';

export function notifyRecordingChanged(): void {
  window.dispatchEvent(new Event(RECORDING_CHANGED_EVENT));
}

export function formatRecordingClock(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  if (h > 0) return `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

export function getRecordingConfig(): Promise<RecordingConfig> {
  return invoke<RecordingConfig>('get_recording_config');
}

export function setRecordingConfig(recording: RecordingConfig): Promise<RecordingConfig> {
  return invoke<RecordingConfig>('set_recording_config', { recording });
}

export function getRecordingStatus(): Promise<RecordingStatus> {
  return invoke<RecordingStatus>('get_recording_status');
}

export function startRecording(): Promise<RecordingStatus> {
  return invoke<RecordingStatus>('start_recording');
}

export function setRecordingPaused(paused: boolean): Promise<RecordingStatus> {
  return invoke<RecordingStatus>('set_recording_paused', { paused });
}

export function addRecordingMarker(label: string): Promise<RecordingStatus> {
  return invoke<RecordingStatus>('add_recording_marker', { label });
}

export function stopRecording(): Promise<RecordingStatus> {
  return invoke<RecordingStatus>('stop_recording');
}

export function listRecordings(): Promise<RecordingEntry[]> {
  return invoke<RecordingEntry[]>('list_recordings');
}

export function deleteRecording(fileName: string): Promise<void> {
  return invoke('delete_recording', { fileName });
}

export function openRecordingsFolder(): Promise<void> {
  return invoke('open_recordings_folder');
}

export function chooseRecordingsFolder(): Promise<string | null> {
  return invoke<string | null>('choose_recordings_folder');
}
