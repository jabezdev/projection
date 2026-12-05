import { useEffect, useState } from 'react';
import { invoke, isTauri } from '../../../api/tauri';

type CaptureStatus = { id: string; name: string; error: string | null };

export function useCaptureProblem(sourceId: string | null) {
  const [problem, setProblem] = useState<string | null>(null);
  useEffect(() => {
    if (!sourceId || !isTauri()) return;
    const check = () => void invoke<CaptureStatus[]>('get_capture_status').then(list => setProblem(list.find(s => s.id === sourceId)?.error ?? null)).catch(() => {});
    check();
    const timer = window.setInterval(check, 1000);
    return () => { window.clearInterval(timer); setProblem(null); };
  }, [sourceId]);
  return problem;
}
