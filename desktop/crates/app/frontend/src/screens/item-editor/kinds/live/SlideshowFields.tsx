import { useState } from 'react';
import { chooseSlideshow } from '../../../../api/presentations';
import type { CaptureSource } from '../../../../api/models';
import { WEB_SIZES } from '../../../../library/liveSources';

export function SlideshowFields({ source, onSource, onError }: { source: CaptureSource | null; onSource: (source: CaptureSource) => void; onError: (message: string) => void }) {
  const show = source?.kind === 'slideshow' ? source : null;
  const [busy, setBusy] = useState(false);
  const choose = async () => {
    setBusy(true); onError('');
    try { const picked = await chooseSlideshow(); if (picked) onSource({ ...picked, mode: show?.mode }); }
    catch (e) { onError(String(e instanceof Error ? e.message : e)); }
    finally { setBusy(false); }
  };
  return <div className="capture-sources">
    <small>A PowerPoint file, played by PowerPoint itself</small>
    {show && <small>{show.id}</small>}
    <div className="capture-pick"><button type="button" disabled={busy} onClick={() => void choose()}>{show ? 'Choose another file…' : 'Choose a PowerPoint file…'}</button></div>
    {show && <label>Picture size<select aria-label="Slide show size" value={show.mode ?? '1920x1080'} onChange={e => onSource({ ...show, mode: e.target.value })}>
      {WEB_SIZES.map(size => <option key={size} value={size}>{size.replace('x', ' × ')}{size === '1280x720' ? ' (lighter)' : ' (sharper)'}</option>)}
    </select></label>}
    <small>Keeps animations, builds, transitions and embedded video. Needs PowerPoint on Windows. The show runs, out of sight, only while this item is cued, and PALTO shows it on the screens like any other picture. Use Previous and Next in the rundown card. If PowerPoint is not there, import the slides as pictures instead.</small>
  </div>;
}
