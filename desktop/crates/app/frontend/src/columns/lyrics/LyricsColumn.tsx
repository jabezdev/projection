import type { CSSProperties, RefObject } from 'react';
import type { SessionItem } from '../../api/models';
import type { ProgramState } from '../../api/useEngine';
import LyricStream from './LyricStream';
import LyricsBar from './LyricsBar';
import NowPlaying from './NowPlaying';
import { useTally } from './tally';
import { useLyricsView } from './useLyricsView';
import { useGraphicOnAir } from './useGraphicOnAir';

const NO_ITEMS: SessionItem[] = [];

type Props = { streamRef: RefObject<HTMLDivElement | null>; items?: SessionItem[]; program: ProgramState | null; onSelect: (item: SessionItem, index?: number) => void; onError?: (message: string) => void };

const ignore = () => {};

export default function LyricsColumn({ streamRef, items, program, onSelect, onError = ignore }: Props) {
  const onAir = useGraphicOnAir(program?.motion, program?.cleared?.graphics);
  const [view, setView] = useLyricsView();
  const tally = useTally(items ?? NO_ITEMS, program);
  const style = { '--grid-cols': view.columns } as CSSProperties;
  return <section className="lyrics-pane" aria-label="Continuous lyrics">
    <LyricsBar view={view} onView={setView}/>
    <div ref={streamRef} className={`pane-scroll lyric-stream ${view.mode === 'grid' ? 'is-grid' : ''}`} style={style}>
      <LyricStream items={items} tally={tally} onSelect={onSelect} onAir={onAir} onError={onError}/>
    </div>
    <NowPlaying items={items ?? NO_ITEMS} nextItemId={program?.next_item_id}/>
  </section>;
}
