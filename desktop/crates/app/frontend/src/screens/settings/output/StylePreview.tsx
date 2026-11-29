import { NativePreview } from '../../../output/NativePreview';

type Props = { target: 'style' | 'confidence-style'; note: string; onReset: () => void };

export default function StylePreview({ target, note, onReset }: Props) {
  return <aside className="settings-preview">
    <div className="preview-label">Live preview</div>
    <div className="settings-native-preview"><NativePreview target={target} label={`${target === 'style' ? 'Projection' : 'Confidence'} style preview`}/></div>
    <p>{note}</p>
    <button onClick={onReset}>Reset all output settings</button>
  </aside>;
}
