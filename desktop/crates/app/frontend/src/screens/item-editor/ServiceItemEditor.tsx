import type { MediaFile, ServiceItem, Song } from '../../api/models';
import { NotesField } from './ItemLayout';
import SongSource from './kinds/SongSource';
import TextItemEditor from './kinds/TextItemEditor';
import CaptureItemEditor from './kinds/CaptureItemEditor';
import PresentationItemEditor from './kinds/PresentationItemEditor';
import ScriptureEditor from './kinds/ScriptureEditor';
import WidgetEditor from './kinds/WidgetEditor';
import SectionItemEditor from './kinds/SectionItemEditor';
import MediaItemEditor from './kinds/MediaItemEditor';
import type { Change, ContentChange } from './kinds/types';

type Props = { item: ServiceItem; songs: Song[]; media: MediaFile[]; onChange: (change: Change) => void; onEditSlides?: () => void };

export default function ServiceItemEditor({ item, songs, media, onChange, onEditSlides }: Props) {
  const content = item.content;
  const setTitle = (title: string) => onChange(i => ({ ...i, title }));
  const setContent: ContentChange = change => onChange(i => ({ ...i, content: change(i.content) }));
  const notes = <NotesField value={item.notes} onChange={value => onChange(i => ({ ...i, notes: value }))}/>;
  if (content.kind === 'song') return <SongSource item={item} song={content} songs={songs} media={media} onChange={onChange} notes={notes}/>;
  const title = <label className="item-field item-title">Title<input aria-label="Item title" value={item.title || ''} onChange={e => setTitle(e.target.value)}/></label>;
  if (content.kind === 'text') return <TextItemEditor content={content} title={title} notes={notes} onContent={setContent}/>;
  if (content.kind === 'capture') return <CaptureItemEditor content={content} title={title} notes={notes} onChange={onChange} onContent={setContent}/>;
  if (content.kind === 'presentation') return <PresentationItemEditor content={content} title={title} notes={notes} onContent={setContent} onEditSlides={onEditSlides}/>;
  if (content.kind === 'scripture') return <>
    <ScriptureEditor item={item} content={content} onTitle={setTitle} onContent={next => setContent(() => next)}/>
    <div className="item-layout item-notes-layout">{notes}</div>
  </>;
  if (content.kind === 'widget') return <WidgetEditor content={content} title={title} notes={notes} onContent={setContent}/>;
  if (content.kind === 'header') return <SectionItemEditor title={item.title} notes={notes} onTitle={setTitle}/>;
  return <MediaItemEditor content={content} media={media} title={title} notes={notes} onContent={setContent}/>;
}
