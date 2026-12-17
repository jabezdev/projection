import { Icon } from '../ui/Icons';
import { KIND_ICON, KIND_NAME } from './liveSources';
import type { MediaKind, SessionItem } from '../api/models';
import { Background, SlidePreview } from '../song/SlidePreview';

export function MediaThumb({ kind, path, badge, small }: { kind: MediaKind; path: string; badge?: string; small?: boolean }) {
  return <div className="thumb">
    {kind === 'audio' ? <span className="thumb-tile"><Icon name="audio"/></span> : <Background path={path} fit="cover" small={small}/>}
    {kind === 'video' && !badge && <span className="thumb-badge"><Icon name="video"/></span>}
    {badge && <span className="thumb-badge">{badge}</span>}
  </div>;
}

export function ItemThumb({ item }: { item: SessionItem }) {
  const kind = item.kind;
  if (kind.kind === 'text') {
    return <div className="thumb"><SlidePreview text={kind.data.steps[0] || ''} background={item.background || ''}/></div>;
  }
  if (kind.kind === 'presentation') {
    const slides = kind.data.slides || [kind.data.path];
    return <div className="thumb"><Background path={slides[0] || ''} fit="contain" small/><span className="thumb-badge">{slides.length}</span></div>;
  }
  if (kind.kind === 'section') return <div className="thumb"><span className="thumb-tile"><small>Section</small></span></div>;
  if (kind.kind === 'capture') return <div className="thumb"><span className="thumb-tile"><Icon name={KIND_ICON[kind.data.source.kind]}/><small>{KIND_NAME[kind.data.source.kind]}</small></span></div>;
  return <MediaThumb kind={kind.kind} path={kind.data.path} small/>;
}
