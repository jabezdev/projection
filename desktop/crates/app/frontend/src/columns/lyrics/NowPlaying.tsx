import { memo } from 'react';
import { usePlayback } from '../../api/playback';
import type { SessionItem } from '../../api/models';
import MediaTransport from './MediaTransport';

export default memo(function NowPlaying({ items, nextItemId }: { items: SessionItem[]; nextItemId?: string | null }) {
  const playback = usePlayback();
  return playback ? <MediaTransport key={playback.session_id} playback={playback} items={items} nextItemId={nextItemId}/> : null;
});

