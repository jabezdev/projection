import CommitInput from './CommitInput';
import type { Backdrop, FeedDef, OutputDef } from '../../../output/outputs';
import type { FeedStatus } from './feed-status';

const SIZES: [string, number, number][] = [
  ['Full HD 1920 x 1080', 1920, 1080],
  ['HD 1280 x 720', 1280, 720],
  ['Lower-third strip 1920 x 360', 1920, 360],
  ['Lower-third strip 1280 x 240', 1280, 240],
  ['4K 3840 x 2160', 3840, 2160],
];
const RATES = [24, 25, 30, 50, 60];

type Props = { output: OutputDef; feed: FeedDef; status?: FeedStatus; onChange: (feed: FeedDef) => void };

export default function FeedSettings({ output, feed, status, onChange }: Props) {
  const patch = (changes: Partial<FeedDef>) => onChange({ ...feed, ...changes });
  const sizeKey = `${feed.width}x${feed.height}`;
  const known = SIZES.some(([, w, h]) => `${w}x${h}` === sizeKey);
  const ndi = feed.ndi;
  const receivers = status?.ndi?.receivers ?? 0;
  return <>
    <fieldset>
      <legend>Picture without a window</legend>
      <label>Size
        <select value={known ? sizeKey : 'custom'} onChange={e => {
          const choice = SIZES.find(([, w, h]) => `${w}x${h}` === e.target.value);
          if (choice) patch({ width: choice[1], height: choice[2] });
        }}>
          {SIZES.map(([label, w, h]) => <option key={label} value={`${w}x${h}`}>{label}</option>)}
          {!known && <option value="custom">{feed.width} x {feed.height}</option>}
        </select>
      </label>
      <label>Frame rate
        <select value={feed.fps} onChange={e => patch({ fps: Number(e.target.value) })}>
          {RATES.map(rate => <option key={rate} value={rate}>{rate} per second</option>)}
        </select>
      </label>
      <label>Background
        <select value={feed.backdrop} onChange={e => patch({ backdrop: e.target.value as Backdrop })}>
          <option value="transparent">Transparent (words only, with alpha)</option>
          <option value="chroma">Solid colour for a chroma key</option>
        </select>
      </label>
      {feed.backdrop === 'chroma' && <label>Key colour
        <input type="color" value={feed.color} onChange={e => patch({ color: e.target.value })}/>
      </label>}
      {feed.backdrop === 'transparent' && <label className="check">
        <input type="checkbox" checked={!feed.straightAlpha} onChange={e => patch({ straightAlpha: !e.target.checked })}/>
        Premultiplied alpha (only if your video software asks for it)
      </label>}
      <small>Drawn on the graphics card without opening a screen. Nothing is drawn while no one uses it.</small>
    </fieldset>
    <fieldset>
      <legend>NDI</legend>
      <label className="check">
        <input type="checkbox" checked={Boolean(ndi)} onChange={e => patch({ ndi: e.target.checked ? { name: '', keySource: false } : undefined })}/>
        Send this picture on the network as an NDI source
      </label>
      {ndi && <>
        <label>Source name
          <CommitInput key={`${output.id}:${ndi.name}`} value={ndi.name} placeholder={`PALTO ${output.name}`} onCommit={name => patch({ ndi: { ...ndi, name } })}/>
        </label>
        {feed.backdrop === 'transparent' && <label className="check">
          <input type="checkbox" checked={ndi.keySource} onChange={e => patch({ ndi: { ...ndi, keySource: e.target.checked } })}/>
          Also send a separate Key source (for switchers that take fill and key)
        </label>}
        {status?.ndi?.error
          ? <p role="alert" className="ui-error">{status.ndi.error}</p>
          : <small>{receivers > 0 ? `${receivers} receiver${receivers > 1 ? 's' : ''} watching.` : 'No receiver is watching yet. Nothing is sent until one connects.'}</small>}
      </>}
      <small>NDI needs the free NDI Runtime from ndi.video/tools on this computer. PALTO starts without it.</small>
    </fieldset>
  </>;
}
