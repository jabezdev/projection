import { useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';

type VideoDecoding = { choice: string; available: { name: string; label: string }[] };

export default function VideoDecodingSettings({ onError }: { onError: (message: string) => void }) {
  const [decoding, setDecoding] = useState<VideoDecoding | null>(null);
  useEffect(() => { void invoke<VideoDecoding>('get_video_decoding').then(setDecoding).catch(e => onError(String(e))); }, [onError]);
  const choose = (choice: string) => {
    void invoke('set_video_decoder', { choice }).then(() => setDecoding(d => d && { ...d, choice })).catch(e => onError(String(e)));
  };
  const options: [string, string][] = [['software', 'Software (CPU)'], ...(decoding?.available.length ? [['auto', 'Automatic (hardware when possible)'] as [string, string]] : []), ...(decoding?.available.map(d => [d.name, d.label] as [string, string]) ?? [])];
  if (decoding && !options.some(([name]) => name === decoding.choice)) options.push([decoding.choice, `${decoding.choice} (not available here)`]);
  return <fieldset><legend>Video decoding</legend>
    <label>Decoder<select aria-label="Video decoder" disabled={!decoding} value={decoding?.choice ?? 'software'} onChange={e => choose(e.target.value)}>{options.map(([name, label]) => <option key={name} value={name}>{label}</option>)}</select></label>
    <small>{!decoding ? 'Looking for hardware decoders…' : decoding.available.length ? 'Hardware decoding takes video work off the processor. It applies to videos started after the change; a video the hardware cannot decode plays in software instead. Check videos on the church PC after changing this.' : 'No hardware decoder was found on this computer, so videos decode in software.'}</small>
  </fieldset>;
}
