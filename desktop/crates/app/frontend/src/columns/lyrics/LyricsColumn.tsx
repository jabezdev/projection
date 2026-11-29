import type { RefObject } from 'react';
import type { SessionItem } from '../../api/models';
import type { ProgramState } from '../../api/useEngine';
import LyricStream from './LyricStream';
import NowPlaying from './NowPlaying';

const NO_ITEMS: SessionItem[] = [];

type Props = { streamRef: RefObject<HTMLDivElement | null>; items?: SessionItem[]; program: ProgramState | null; onSelect: (item: SessionItem, index?: number) => void };

export default function LyricsColumn({ streamRef, items, program, onSelect }: Props) {
  return <section className="lyrics-pane" aria-label="Continuous lyrics">
    <div ref={streamRef} className="pane-scroll lyric-stream">
      <LyricStream items={items} activeId={program?.active_item_id} activeStep={program?.active_step_index} onSelect={onSelect}/>
    </div>
    <NowPlaying items={items ?? NO_ITEMS} nextItemId={program?.next_item_id}/>
  </section>;
}
