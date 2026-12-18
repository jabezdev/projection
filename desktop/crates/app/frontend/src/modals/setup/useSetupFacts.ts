import { useEffect, useState } from 'react';
import { invoke } from '../../api/tauri';
import { defaultOutputConfig, type OutputConfig } from '../../output/outputState';
import type { SetupFacts } from './setupSteps';

type Displays = { monitors: unknown[]; shown: boolean; outputs: Record<string, { monitor: number | null }> };

export function useSetupFacts(config: OutputConfig): SetupFacts {
  const [displays, setDisplays] = useState<Displays | null>(null);
  const [remoteOn, setRemoteOn] = useState(false);
  useEffect(() => {
    const load = () => {
      void invoke<Displays>('get_output_displays').then(setDisplays, () => {});
      void invoke<{ lan_enabled: boolean }>('get_remote_status').then(status => setRemoteOn(status.lan_enabled), () => {});
    };
    load();
    const timer = window.setInterval(load, 3000);
    return () => window.clearInterval(timer);
  }, []);
  return {
    monitors: displays?.monitors.length ?? 0,
    projectionAssigned: displays?.outputs.projection?.monitor != null,
    shown: displays?.shown ?? false,
    lookChanged: JSON.stringify(config) !== JSON.stringify(defaultOutputConfig),
    remoteOn,
  };
}
