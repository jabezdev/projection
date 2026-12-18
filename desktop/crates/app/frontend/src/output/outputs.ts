import { useCallback, useEffect, useState } from 'react';
import { invoke, listen } from '../api/tauri';

export type OutputKind = 'audience' | 'stage' | 'lowerThird';
export type MaskShape = 'none' | 'rounded' | 'ellipse' | 'arch';
export type TestPattern = 'none' | 'identify' | 'color_bars' | 'grid' | 'safe_area' | 'white';

export type OutputLayers = {
  background: boolean;
  words: boolean;
  graphics: boolean;
  lowerThird: boolean;
  overlays: boolean;
};

export type OutputMask = {
  shape: MaskShape;
  feather: number;
  top: number;
  right: number;
  bottom: number;
  left: number;
};

export type OutputWall = {
  columns: number;
  rows: number;
  column: number;
  row: number;
  overlap: number;
  gamma: number;
};

export type OutputGeometry = {
  x: number;
  y: number;
  width: number;
  height: number;
};

export type Backdrop = 'transparent' | 'chroma';
export type TextFormat = 'text' | 'subtitles';

export type FeedDef = {
  width: number;
  height: number;
  fps: number;
  backdrop: Backdrop;
  color: string;
  straightAlpha: boolean;
  ndi?: { name: string; keySource: boolean };
  record: { folder: string; alpha: boolean };
};

export type ShareDef = { key: string };
export type TextFileDef = { path: string; format: TextFormat };

export type OutputDef = {
  id: string;
  name: string;
  kind: OutputKind;
  look?: string;
  layers: OutputLayers;
  maxLines: number;
  inset: number;
  mirror: boolean;
  mask: OutputMask;
  wall?: OutputWall;
  hideCursor: boolean;
  feed?: FeedDef;
  share?: ShareDef;
  textFile?: TextFileDef;
};

export type OutputsConfig = {
  version: number;
  outputs: OutputDef[];
};

export const MAX_OUTPUTS = 8;
export const MAIN_AUDIENCE = 'projection';
export const MAIN_STAGE = 'confidence';

export const defaultOutputLayers: OutputLayers = {
  background: true,
  words: true,
  graphics: true,
  lowerThird: true,
  overlays: true,
};

export const defaultOutputMask: OutputMask = {
  shape: 'none',
  feather: 0,
  top: 0,
  right: 0,
  bottom: 0,
  left: 0,
};

export const defaultOutputsConfig: OutputsConfig = {
  version: 1,
  outputs: [
    { id: MAIN_AUDIENCE, name: 'Projection', kind: 'audience', layers: { ...defaultOutputLayers }, maxLines: 0, inset: 0, mirror: false, mask: { ...defaultOutputMask }, hideCursor: true },
    { id: MAIN_STAGE, name: 'Confidence', kind: 'stage', layers: { ...defaultOutputLayers }, maxLines: 0, inset: 0, mirror: false, mask: { ...defaultOutputMask }, hideCursor: true },
  ],
};

export function isPermanentOutput(id: string): boolean {
  return id === MAIN_AUDIENCE || id === MAIN_STAGE;
}

export function outputKindLabel(kind: OutputKind): string {
  if (kind === 'stage') return 'Stage';
  if (kind === 'lowerThird') return 'Lower third';
  return 'Audience';
}

export function isFeed(output: OutputDef): boolean {
  return output.feed !== undefined;
}

export function useOutputsConfig(onError?: (message: string) => void) {
  const [config, setConfig] = useState<OutputsConfig>(defaultOutputsConfig);
  const load = useCallback(() => {
    void invoke<OutputsConfig>('get_outputs').then(value => { if (value?.outputs?.length) setConfig(value); }).catch(e => onError?.(String(e)));
  }, [onError]);

  useEffect(() => {
    let disposed = false;
    let cleanup: (() => void) | undefined;
    void listen<OutputsConfig>('output:list-changed', ({ payload }) => {
      if (!disposed && payload?.outputs?.length) setConfig(payload);
    }).then(unlisten => {
      if (disposed) unlisten();
      else cleanup = unlisten;
    });
    load();
    return () => { disposed = true; cleanup?.(); };
  }, [load]);

  const add = async (kind: OutputKind) => {
    const next = await invoke<OutputsConfig>('add_output', { kind });
    setConfig(next);
    return next;
  };
  const addFeed = async (kind: OutputKind) => {
    const next = await invoke<OutputsConfig>('add_feed_output', { kind });
    setConfig(next);
    return next;
  };
  const update = async (output: OutputDef) => {
    const next = await invoke<OutputsConfig>('update_output', { output });
    setConfig(next);
    return next;
  };
  const remove = async (id: string) => {
    const next = await invoke<OutputsConfig>('remove_output', { id });
    setConfig(next);
    return next;
  };
  return { config, add, addFeed, update, remove, reload: load };
}
