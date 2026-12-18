import { Icon } from '../../../ui/Icons';
import { clock, formatBytes, type MediaInfoData } from '../mediaJob';

const rate = (fps: number) => `${Number.isInteger(fps) ? fps : fps.toFixed(2)} frames per second`;

export function TechnicalFacts({ info }: { info: MediaInfoData }) {
  return <>
    {info.videoCodec
      ? <div><dt>Picture</dt><dd>{info.width} by {info.height}, {rate(info.fps)}, {info.videoCodec}{info.alpha ? ', transparent' : ''}</dd></div>
      : info.width > 0 && info.height > 0 && <div><dt>Picture</dt><dd>{info.width} by {info.height}</dd></div>}
    {info.audioCodec && <div><dt>Sound</dt><dd>{info.audioCodec}</dd></div>}
    {info.durationMs !== null && <div><dt>Length</dt><dd>{clock(info.durationMs)}</dd></div>}
    {info.sizeBytes > 0 && <div><dt>Size</dt><dd>{formatBytes(info.sizeBytes)}</dd></div>}
  </>;
}

type LighterProps = { info: MediaInfoData; busy: boolean; onMake: () => void; onExtractAudio?: () => void };

export function LighterCopy({ info, busy, onMake, onExtractAudio }: LighterProps) {
  if (!info.videoCodec) return null;
  return <div className="library-heavy">
    {info.heavy.length > 0 && <p><strong>This video is heavy for a church computer.</strong> {info.heavy.map(reason => reason.charAt(0).toUpperCase() + reason.slice(1)).join('. ')}. It may stutter on a weaker PC.</p>}
    <button disabled={busy || !info.canConvert} onClick={onMake}><Icon name="import"/>Make a lighter copy</button>
    <small>{info.canConvert ? 'Saves a 1080p, 30 frames per second copy next to the original, which stays untouched.' : 'Not available: this computer has no FFmpeg encoder for it. Reinstall PALTO to restore it.'}</small>
    {info.canExtractAudio && onExtractAudio && <button disabled={busy} onClick={onExtractAudio}><Icon name="audio"/>Extract audio copy</button>}
  </div>;
}

export function RotateButtons({ busy, onTurn, onCrop }: { busy: boolean; onTurn: (quarterTurns: number) => void; onCrop: () => void }) {
  return <div className="library-heavy">
    <div className="seam-row"><button disabled={busy} onClick={() => onTurn(3)}>Turn left</button><button disabled={busy} onClick={() => onTurn(1)}>Turn right</button><button disabled={busy} onClick={onCrop}>Crop…</button></div>
    <small>Saves a turned or cropped copy and leaves the original untouched.</small>
  </div>;
}
