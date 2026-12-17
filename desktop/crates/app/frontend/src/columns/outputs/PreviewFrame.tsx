import type { CSSProperties } from 'react';
import { LiveMonitor, NativePreview } from '../../output/NativePreview';

type Props = { target: string; label: string; aspect: number; className?: string; live?: boolean };

export default function PreviewFrame({ target, label, aspect, className, live = true }: Props) {
  return <div className="preview-viewport">
    <div className={className ? `output-preview-frame ${className}` : 'output-preview-frame'} style={{ '--output-aspect': aspect } as CSSProperties}>
      {live ? <LiveMonitor target={target} label={label}/> : <NativePreview target={target} label={label}/>}
    </div>
  </div>;
}
