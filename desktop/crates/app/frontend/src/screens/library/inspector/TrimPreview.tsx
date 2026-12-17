import { useRef } from 'react';
import { mediaSource } from '../../../library/media';
import type { MediaFile } from '../../../api/models';

type Props = { media: MediaFile; onStart: (ms: number) => void; onEnd: (ms: number) => void };

export default function TrimPreview({ media, onStart, onEnd }: Props) {
  const player = useRef<HTMLVideoElement & HTMLAudioElement>(null);
  const here = () => Math.round((player.current?.currentTime ?? 0) * 1000);
  const source = mediaSource(media.path ?? '');
  return <div className="library-trim">
    {media.kind === 'video' ? <video ref={player} className="library-player" controls muted src={source} preload="metadata"/> : <audio ref={player} controls src={source} preload="metadata"/>}
    <div className="seam-row"><button type="button" onClick={() => onStart(here())}>Start here</button><button type="button" onClick={() => onEnd(here())}>End here</button></div>
  </div>;
}
