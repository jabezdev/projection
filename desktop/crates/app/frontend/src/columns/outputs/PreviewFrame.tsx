import type { CSSProperties } from 'react';
import { LiveMonitor } from '../../output/NativePreview';

type Props = { target: 'projection' | 'confidence'; label: string; aspect: number; className?: string };

export default function PreviewFrame({ target, label, aspect, className }: Props) {
  return <div className="preview-viewport">
    <div className={className ? `output-preview-frame ${className}` : 'output-preview-frame'} style={{ '--output-aspect': aspect } as CSSProperties}><LiveMonitor target={target} label={label}/></div>
  </div>;
}
