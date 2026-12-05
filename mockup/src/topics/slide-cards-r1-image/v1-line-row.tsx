import { Img, Muted, Tag, tallyClass } from '../../kit';
import { Frame, Pair } from '../_slide-cards/frame';

export const title = 'One row';
export const idea = 'The image takes one row the height of two lyric lines: small thumbnail, title, kind and fit. The stream keeps one rhythm and an image never pushes the songs off screen.';

export default function Variant() {
  return <Frame><Pair render={(live, flip) =>
    <button className={`wf-list-item${tallyClass(live && 'air')}`} style={{ marginTop: 0, borderWidth: '0 0 1px 0', padding: '6px 12px' }} onClick={flip}>
      <Img w={96}/><b className="wf-grow">Welcome</b><Muted>Image, fits the screen</Muted>{live && <Tag round>● on air</Tag>}
    </button>}/></Frame>;
}
