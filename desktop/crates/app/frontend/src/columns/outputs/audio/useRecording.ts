import { useCallback, useEffect, useState } from 'react';
import {
  addRecordingMarker,
  getRecordingStatus,
  IDLE_RECORDING_STATUS,
  notifyRecordingChanged,
  RECORDING_CHANGED_EVENT,
  setRecordingPaused,
  startRecording,
  stopRecording,
  type RecordingStatus,
} from '../../../api/recording';

const POLL_MS = 250;

export function useRecording(watch: boolean, onError: (message: string) => void) {
  const [status, setStatus] = useState<RecordingStatus>(IDLE_RECORDING_STATUS);
  const [busy, setBusy] = useState(false);

  const poll = useCallback(() => {
    void getRecordingStatus()
      .then(next => { if (next) setStatus(next); })
      .catch(() => {});
  }, []);

  useEffect(() => {
    poll();
    const onChanged = () => poll();
    window.addEventListener(RECORDING_CHANGED_EVENT, onChanged);
    return () => window.removeEventListener(RECORDING_CHANGED_EVENT, onChanged);
  }, [poll]);

  useEffect(() => {
    if (!watch && !status.active) return;
    const timer = window.setInterval(poll, POLL_MS);
    return () => window.clearInterval(timer);
  }, [watch, status.active, poll]);

  const runAction = async (fn: () => Promise<RecordingStatus>) => {
    setBusy(true);
    try {
      const next = await fn();
      if (next) setStatus(next);
      notifyRecordingChanged();
    } catch (e) {
      onError(String(e));
    } finally {
      setBusy(false);
    }
  };

  return {
    status,
    busy,
    start: () => runAction(startRecording),
    togglePause: () => runAction(() => setRecordingPaused(!status.paused)),
    stop: () => runAction(stopRecording),
    mark: (label: string) => runAction(() => addRecordingMarker(label)),
  };
}
