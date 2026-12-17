import { useCallback, useEffect, useRef, useState } from 'react';
import { invoke, isTauri } from '../../api/tauri';

export type Finding = { level: 'fail' | 'warn' | 'ok' | 'info'; area: string; text: string; next: string | null; item_id: string | null };
export type Check = { service: string | null; problems: Finding[]; passed: string[] };

const SETTLE_MS = 2500;

export function useServiceCheck(serviceId: string | undefined, outputsShown: boolean): [number, () => void] {
  const [problems, setProblems] = useState(0);
  const announced = useRef(new Set<string>());
  useEffect(() => {
    if (!isTauri() || !serviceId || outputsShown || announced.current.has(serviceId)) return;
    const timer = setTimeout(() => {
      invoke<Check | undefined>('check_service', { full: false }).then(check => {
        announced.current.add(serviceId);
        setProblems(check?.problems.length ?? 0);
      }, () => {});
    }, SETTLE_MS);
    return () => clearTimeout(timer);
  }, [serviceId, outputsShown]);
  const dismiss = useCallback(() => setProblems(0), []);
  return [problems, dismiss];
}
