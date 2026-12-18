import { useEffect, useState } from 'react';
import { getSlideshowState, stepSlideshow, type SlideshowState } from '../../../api/presentations';

export default function SlideshowControls({ id, live }: { id: string; live: boolean }) {
  const [state, setState] = useState<SlideshowState | null>(null);
  useEffect(() => {
    if (!live) return;
    let off = false;
    const read = () => void getSlideshowState(id).then(next => { if (!off) setState(next); }).catch(() => {});
    read();
    const timer = window.setInterval(read, 700);
    return () => { off = true; window.clearInterval(timer); };
  }, [id, live]);
  const shown = live ? state : null;
  return <div className="seam-row page-controls" role="group" aria-label="Slide show controls">
    <button disabled={!live} onClick={() => void stepSlideshow(id, 'first')}>First</button>
    <button disabled={!live} onClick={() => void stepSlideshow(id, 'previous')}>Previous</button>
    <button disabled={!live} onClick={() => void stepSlideshow(id, 'next')}>Next</button>
    <button disabled={!live} onClick={() => void stepSlideshow(id, 'last')}>Last</button>
    <span className="slide-count" role="status">{shown && shown.count ? `Slide ${shown.slide} of ${shown.count}` : live ? 'Starting…' : 'Not started'}</span>
  </div>;
}
