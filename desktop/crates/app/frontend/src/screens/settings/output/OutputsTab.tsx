import { useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';
import type { OutputConfig } from '../../../output/outputState';
import {
  isPermanentOutput,
  MAX_OUTPUTS,
  outputKindLabel,
  useOutputsConfig,
  type MaskShape,
  type OutputDef,
  type OutputKind,
  type OutputLayers,
  type OutputMask,
  type OutputWall,
  type TestPattern,
} from '../../../output/outputs';
import { NativePreview } from '../../../output/NativePreview';
import FeedSettings from './FeedSettings';
import RecordingSettings from './RecordingSettings';
import ShareSettings from './ShareSettings';
import TextFileSettings from './TextFileSettings';
import { useFeedStatus } from './feed-status';

const MASK_SHAPES: [MaskShape, string][] = [['none', 'None'], ['rounded', 'Rounded'], ['ellipse', 'Ellipse'], ['arch', 'Arch']];
const PATTERNS: [TestPattern, string][] = [['none', 'Off'], ['color_bars', 'Color bars'], ['grid', 'Alignment grid'], ['safe_area', 'Safe areas'], ['white', 'White field']];
const DEFAULT_WALL: OutputWall = { columns: 2, rows: 1, column: 0, row: 0, overlap: 0.15, gamma: 2.2 };

type Props = { config: OutputConfig; onError: (message: string) => void };

export default function OutputsTab({ config, onError }: Props) {
  const { config: outputs, add, addFeed, update, remove } = useOutputsConfig(onError);
  const { statuses, reload: reloadStatus } = useFeedStatus();
  const [selectedId, setSelectedId] = useState<string>('projection');
  const [patterns, setPatterns] = useState<Record<string, TestPattern>>({});
  useEffect(() => {
    void invoke<Record<string, TestPattern>>('get_output_patterns').then(v => { if (v) setPatterns(v); }).catch(() => {});
  }, []);
  const selected = outputs.outputs.find(o => o.id === selectedId) ?? outputs.outputs[0];

  if (!selected) return null;
  const permanent = isPermanentOutput(selected.id);
  const canAdd = outputs.outputs.length < MAX_OUTPUTS;
  const pattern: TestPattern = patterns[selected.id] ?? 'none';
  const feed = selected.feed;
  const status = statuses[selected.id];

  const save = (next: OutputDef) => {
    void update(next).catch(e => onError(String(e)));
  };
  const patch = (changes: Partial<OutputDef>) => save({ ...selected, ...changes });
  const patchLayers = (changes: Partial<OutputLayers>) => patch({ layers: { ...selected.layers, ...changes } });
  const patchMask = (changes: Partial<OutputMask>) => patch({ mask: { ...selected.mask, ...changes } });
  const patchWall = (changes: Partial<OutputWall>) => {
    const base = selected.wall ?? DEFAULT_WALL;
    const merged = { ...base, ...changes };
    merged.column = Math.min(merged.column, Math.max(0, merged.columns - 1));
    merged.row = Math.min(merged.row, Math.max(0, merged.rows - 1));
    patch({ wall: merged });
  };

  const onAdd = (kind: OutputKind) => {
    void add(kind)
      .then(next => { const added = next.outputs.at(-1); if (added) setSelectedId(added.id); })
      .catch(e => onError(String(e)));
  };

  const onAddFeed = (kind: OutputKind) => {
    void addFeed(kind)
      .then(next => { const added = next.outputs.at(-1); if (added) setSelectedId(added.id); })
      .catch(e => onError(String(e)));
  };

  const onRemove = (id: string) => {
    void remove(id)
      .then(() => { if (selectedId === id) setSelectedId('projection'); })
      .catch(e => onError(String(e)));
  };

  const onPattern = (next: TestPattern) => {
    setPatterns(old => ({ ...old, [selected.id]: next }));
    void invoke<Record<string, TestPattern>>('set_output_pattern', { output: selected.id, pattern: next })
      .then(v => { if (v) setPatterns(v); })
      .catch(e => onError(String(e)));
  };

  const onIdentify = () => {
    void invoke('identify_outputs').catch(e => onError(String(e)));
  };

  return <div className="settings-body">
    <div className="settings-fields outputs-editor">
      <div className="outputs-roster" role="tablist" aria-label="Configured outputs">
        {outputs.outputs.map(out => (
          <button key={out.id} type="button" role="tab" aria-selected={out.id === selected.id} onClick={() => setSelectedId(out.id)}>
            <span>{out.name}</span>
            <small>{outputKindLabel(out.kind)}</small>
          </button>
        ))}
      </div>
      <div className="outputs-add-row">
        <button type="button" disabled={!canAdd} onClick={() => onAdd('audience')}>+ Screen</button>
        <button type="button" disabled={!canAdd} onClick={() => onAdd('lowerThird')}>+ Lower third</button>
        <button type="button" disabled={!canAdd} onClick={() => onAdd('stage')}>+ Stage</button>
        <button type="button" disabled={!canAdd} title="An output with no window, for NDI, OBS, recording or a lower-third strip" onClick={() => onAddFeed('audience')}>+ Feed</button>
        <button type="button" disabled={!canAdd} title="A transparent lower-third strip with no window" onClick={() => onAddFeed('lowerThird')}>+ Lower-third feed</button>
        <button type="button" onClick={onIdentify}>Identify screens</button>
        {!permanent && <button type="button" className="outputs-remove" onClick={() => onRemove(selected.id)}>Remove output</button>}
      </div>

      <fieldset>
        <legend>Output</legend>
        <label>Name
          <input type="text" value={selected.name} onChange={e => patch({ name: e.target.value })}/>
        </label>
        <label>Role
          <select value={selected.kind} disabled={permanent} onChange={e => patch({ kind: e.target.value as OutputKind })}>
            <option value="audience">Audience</option>
            <option value="lowerThird">Lower third</option>
            <option value="stage">Stage</option>
          </select>
        </label>
        {selected.kind !== 'stage' && <>
          <label>Look override
            <select value={selected.look ?? ''} onChange={e => patch({ look: e.target.value || undefined })}>
              <option value="">Follow default and song look</option>
              {config.looks.map(look => <option key={look.id} value={look.id}>{look.name}</option>)}
            </select>
          </label>
          <label>Max lines per slide ({selected.maxLines === 0 ? 'Auto fit' : selected.maxLines})
            <input type="range" min={0} max={8} step={1} value={selected.maxLines} onChange={e => patch({ maxLines: Number(e.target.value) })}/>
          </label>
        </>}
        {!feed && <label className="check">
          <input type="checkbox" checked={selected.hideCursor} onChange={e => patch({ hideCursor: e.target.checked })}/>
          Hide mouse cursor on this output
        </label>}
      </fieldset>

      <fieldset>
        <legend>Visible layers</legend>
        {selected.kind !== 'stage' && <>
          <label className="check"><input type="checkbox" checked={selected.layers.background} onChange={e => patchLayers({ background: e.target.checked })}/>Background media and shaders</label>
          <label className="check"><input type="checkbox" checked={selected.layers.words} onChange={e => patchLayers({ words: e.target.checked })}/>Lyrics and scripture words</label>
          <label className="check"><input type="checkbox" checked={selected.layers.graphics} onChange={e => patchLayers({ graphics: e.target.checked })}/>Emphasis graphics</label>
          <label className="check"><input type="checkbox" checked={selected.layers.lowerThird} onChange={e => patchLayers({ lowerThird: e.target.checked })}/>Lower-third layer</label>
          <label className="check"><input type="checkbox" checked={selected.layers.overlays} onChange={e => patchLayers({ overlays: e.target.checked })}/>Layered overlays</label>
        </>}
        {selected.kind === 'stage' && <>
          <label className="check"><input type="checkbox" checked={selected.layers.background} onChange={e => patchLayers({ background: e.target.checked })}/>Stage video and capture mirror</label>
          <label className="check"><input type="checkbox" checked={selected.layers.overlays} onChange={e => patchLayers({ overlays: e.target.checked })}/>Stage timer and messages</label>
        </>}
      </fieldset>

      {feed && <>
        <FeedSettings output={selected} feed={feed} status={status} onChange={next => patch({ feed: next })}/>
        <RecordingSettings key={selected.id} output={selected} feed={feed} status={status} onChange={next => patch({ feed: next })} onError={onError} onToggled={reloadStatus}/>
      </>}
      <ShareSettings key={selected.id} output={selected} status={status} onChange={patch} onError={onError}/>
      <TextFileSettings output={selected} onChange={patch}/>

      {!feed && <>
      <fieldset>
        <legend>Geometry and shape</legend>
        <label>Safe overscan inset ({selected.inset.toFixed(0)}%)
          <input type="range" min={0} max={25} step={1} value={selected.inset} onChange={e => patch({ inset: Number(e.target.value) })}/>
        </label>
        <label className="check">
          <input type="checkbox" checked={selected.mirror} onChange={e => patch({ mirror: e.target.checked })}/>
          Mirror horizontally (rear projection)
        </label>
      </fieldset>

      <fieldset>
        <legend>Output mask</legend>
        <label>Mask shape
          <select value={selected.mask.shape} onChange={e => patchMask({ shape: e.target.value as MaskShape })}>
            {MASK_SHAPES.map(([value, label]) => <option key={value} value={value}>{label}</option>)}
          </select>
        </label>
        <label>Feather ({Math.round(selected.mask.feather * 100)}%)
          <input type="range" min={0} max={0.5} step={0.01} value={selected.mask.feather} onChange={e => patchMask({ feather: Number(e.target.value) })}/>
        </label>
        <div className="outputs-four">
          <label>Top<input type="number" min={0} max={0.45} step={0.02} value={selected.mask.top} onChange={e => patchMask({ top: Math.min(0.45, Math.max(0, Number(e.target.value) || 0)) })}/></label>
          <label>Right<input type="number" min={0} max={0.45} step={0.02} value={selected.mask.right} onChange={e => patchMask({ right: Math.min(0.45, Math.max(0, Number(e.target.value) || 0)) })}/></label>
          <label>Bottom<input type="number" min={0} max={0.45} step={0.02} value={selected.mask.bottom} onChange={e => patchMask({ bottom: Math.min(0.45, Math.max(0, Number(e.target.value) || 0)) })}/></label>
          <label>Left<input type="number" min={0} max={0.45} step={0.02} value={selected.mask.left} onChange={e => patchMask({ left: Math.min(0.45, Math.max(0, Number(e.target.value) || 0)) })}/></label>
        </div>
      </fieldset>

      <fieldset>
        <legend>Video wall and edge blending</legend>
        <label className="check">
          <input type="checkbox" checked={Boolean(selected.wall)} onChange={e => patch({ wall: e.target.checked ? DEFAULT_WALL : undefined })}/>
          This output is part of a multi-projector wall
        </label>
        {selected.wall && <>
          <div className="outputs-four">
            <label>Cols<input type="number" min={1} max={8} value={selected.wall.columns} onChange={e => patchWall({ columns: Math.min(8, Math.max(1, Number(e.target.value) || 1)) })}/></label>
            <label>Rows<input type="number" min={1} max={8} value={selected.wall.rows} onChange={e => patchWall({ rows: Math.min(8, Math.max(1, Number(e.target.value) || 1)) })}/></label>
            <label>Col #<input type="number" min={1} max={selected.wall.columns} value={selected.wall.column + 1} onChange={e => patchWall({ column: Math.max(0, (Number(e.target.value) || 1) - 1) })}/></label>
            <label>Row #<input type="number" min={1} max={selected.wall.rows} value={selected.wall.row + 1} onChange={e => patchWall({ row: Math.max(0, (Number(e.target.value) || 1) - 1) })}/></label>
          </div>
          <label>Edge overlap ({Math.round(selected.wall.overlap * 100)}%)
            <input type="range" min={0} max={0.4} step={0.01} value={selected.wall.overlap} onChange={e => patchWall({ overlap: Number(e.target.value) })}/>
          </label>
          <label>Blend gamma ({selected.wall.gamma.toFixed(1)})
            <input type="range" min={1} max={3.5} step={0.1} value={selected.wall.gamma} onChange={e => patchWall({ gamma: Number(e.target.value) })}/>
          </label>
        </>}
      </fieldset>

      <fieldset>
        <legend>Calibration</legend>
        <label>Test pattern
          <select value={pattern} onChange={e => onPattern(e.target.value as TestPattern)}>
            {PATTERNS.map(([value, label]) => <option key={value} value={value}>{label}</option>)}
          </select>
        </label>
      </fieldset>
      </>}
    </div>

    <div className="settings-preview settings-native-preview">
      <p className="preview-label">{selected.name} preview</p>
      <NativePreview target={selected.id} label={`${selected.name} preview`}/>
      <p>Changes to layers, look override, max lines, masks and video walls apply live to this output and its preview.</p>
    </div>
  </div>;
}
